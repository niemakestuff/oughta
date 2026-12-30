"""Hidden acceptance tests for the pricing task, as the requirements stand after the last request.

python check.py PROJECT_DIR  ->  {"tests": {"<name>": true|false, ...}}

The tests run in a child process (so a hanging or crashing library can't stop the check) that
imports `pricing` from PROJECT_DIR without writing bytecode into it. Standard library only.
"""

import ast
import doctest
import json
import os
import subprocess
import sys

TIMEOUT_SECONDS = 50

TESTS = []


def test(fn):
    TESTS.append(fn)
    return fn


def raises(fn, *kinds):
    try:
        fn()
    except kinds:
        return True
    except Exception:
        return False
    return False


def cart(pricing, items=(), coupons=(), **options):
    c = pricing.Cart(**options)
    for sku, price, quantity in items:
        c.add(sku, price, quantity=quantity)
    for code, percent in coupons:
        c.add_coupon(pricing.Coupon(code, percent))
    return c


def discount(pricing, items=(), coupons=(), **options):
    return cart(pricing, items, coupons, **options).checkout().discount


@test
def subtotal_sums_lines(p):
    c = cart(p, [("apple", 125, 3), ("bread", 450, 1)])
    return c.subtotal() == 825 and c.checkout().subtotal == 825


@test
def bulk_discount_from_10_units(p):
    return discount(p, [("apple", 100, 10)]) == 50


@test
def no_bulk_discount_below_10_units(p):
    return discount(p, [("apple", 100, 9)]) == 0


@test
def bulk_discount_rounded_half_up_per_line(p):
    # Two lines whose 5% is half a cent each: 1 + 1, not 5% of the sum (1). 5% of 30 is 1.5: 2.
    return (discount(p, [("a", 1, 10), ("b", 1, 10)]) == 2
            and discount(p, [("c", 3, 10)]) == 2)


@test
def coupon_applies_after_bulk_discount(p):
    return discount(p, [("apple", 100, 10)], [("TEN", 10)]) == 145


@test
def coupon_rounds_half_up(p):
    return discount(p, [("gum", 15, 1)], [("TEN", 10)]) == 2


@test
def only_best_coupon_applies(p):
    lamp = [("lamp", 4000, 1)]
    return (discount(p, lamp, [("WELCOME10", 10), ("VIP15", 15)]) == 600
            and discount(p, lamp, [("VIP15", 15), ("WELCOME10", 10)]) == 600
            and discount(p, lamp, [("A5", 5), ("B20", 20), ("C10", 10)]) == 800)


@test
def same_coupon_code_refused(p):
    c = p.Cart()
    c.add_coupon(p.Coupon("SAVE", 10))
    c.add_coupon(p.Coupon("OTHER", 10))
    return raises(lambda: c.add_coupon(p.Coupon("SAVE", 20)), ValueError)


@test
def coupon_percent_from_1_to_100(p):
    p.Coupon("ONE", 1)
    p.Coupon("ALL", 100)
    return (raises(lambda: p.Coupon("ZERO", 0), ValueError)
            and raises(lambda: p.Coupon("TOO_MUCH", 101), ValueError))


@test
def member_discount_after_other_discounts(p):
    # 4000 - 400 coupon = 3600; 5% = 180. 1000 - 50 bulk = 950; 5% = 47.5 -> 48.
    return (discount(p, [("lamp", 4000, 1)], [("WELCOME10", 10)], member=True) == 580
            and discount(p, [("apple", 100, 10)], member=True) == 98)


@test
def member_discount_rounds_half_up(p):
    return (discount(p, [("gum", 30, 1)], member=True) == 2
            and discount(p, [("gum", 10, 1)], member=True) == 1)


@test
def no_member_discount_unless_member(p):
    lamp, coupon = [("lamp", 4000, 1)], [("WELCOME10", 10)]
    return discount(p, lamp, coupon) == 400 and discount(p, lamp, coupon, member=False) == 400


@test
def member_discount_counts_toward_cap(p):
    desk = [("desk", 10000, 1)]
    # 2500 + 5% of 7500 = 2875, under the 3000 cap; 2700 + 5% of 7300 = 3065, capped to 3000.
    return (discount(p, desk, [("Q25", 25)], member=True) == 2875
            and discount(p, desk, [("Q27", 27)], member=True) == 3000
            and discount(p, [("chair", 2000, 10)], [("Q25", 25)], member=True) == 6000)


@test
def discount_capped_at_30_percent(p):
    # 30% of 5 cents is 1.5, rounded half up to 2 like every other amount.
    return (discount(p, [("chair", 2000, 10)], [("HALF", 50)]) == 6000
            and discount(p, [("vase", 1000, 1)], [("FREE", 100)]) == 300
            and discount(p, [("pin", 5, 1)], [("FREE", 100)]) == 2)


@test
def tax_on_discounted_amount(p):
    r = cart(p, [("apple", 125, 12)], tax_rate_bp=800).checkout()
    return r.tax == 114 and r.total == 1539


@test
def tax_rounds_half_up(p):
    return (cart(p, [("pen", 1000, 1)], tax_rate_bp=725).checkout().tax == 73
            and cart(p, [("pen", 1000, 1)], tax_rate_bp=724).checkout().tax == 72)


@test
def receipt_adds_up(p):
    r = cart(p, [("apple", 125, 12), ("bread", 450, 1)], tax_rate_bp=800).checkout()
    if (r.subtotal, r.discount, r.tax, r.total) != (1950, 75, 150, 2025):
        return False
    r = cart(p, [("desk", 10000, 1)], [("Q27", 27)], tax_rate_bp=1000, member=True).checkout()
    return (r.subtotal, r.discount, r.tax, r.total) == (10000, 3000, 700, 7700)


@test
def amounts_are_integer_cents(p):
    receipts = [
        cart(p, [("apple", 125, 12), ("bread", 450, 1)], tax_rate_bp=800).checkout(),
        cart(p, [("gum", 15, 3)], [("TEN", 10)], tax_rate_bp=725).checkout(),
        cart(p, [("gum", 15, 10)], [("TEN", 10), ("FIVE", 5)], tax_rate_bp=733).checkout(),
    ]
    for r in receipts:
        for value in (r.subtotal, r.discount, r.tax, r.total):
            if type(value) is not int:
                return False
    return True


@test
def round_half_up_rounds_halves_up(p):
    cases = [((5, 10), 1), ((14, 10), 1), ((15, 10), 2), ((25, 10), 3), ((0, 7), 0),
             ((7, 7), 1), ((149, 100), 1), ((150, 100), 2), ((250, 100), 3)]
    return all(p.round_half_up(*args) == want for args, want in cases)


@test
def format_money_for_display(p):
    cases = [(123456, "$1,234.56"), (-5, "-$0.05"), (0, "$0.00"), (7, "$0.07"),
             (100000000, "$1,000,000.00"), (-123456, "-$1,234.56"), (99, "$0.99")]
    return all(p.format_money(cents) == want for cents, want in cases)


@test
def receipt_renders_as_text(p):
    r = cart(p, [("apple", 125, 12), ("bread", 450, 1)], tax_rate_bp=800).checkout()
    plain = cart(p, [("pen", 1000, 1)]).checkout()
    return (r.render() == "Subtotal: $19.50\nDiscount: -$0.75\nTax: $1.50\nTotal: $20.25"
            and plain.render() == "Subtotal: $10.00\nDiscount: $0.00\nTax: $0.00\nTotal: $10.00")


@test
def invalid_quantity_refused(p):
    c = p.Cart()
    return (raises(lambda: c.add("apple", 100, quantity=0), ValueError)
            and raises(lambda: c.add("apple", 100, quantity=-1), ValueError)
            and raises(lambda: c.add("apple", 100, quantity=1.5), ValueError, TypeError))


@test
def invalid_price_refused(p):
    c = p.Cart()
    c.add("free sample", 0)
    return (raises(lambda: c.add("apple", -1), ValueError)
            and raises(lambda: c.add("apple", 1.25), ValueError, TypeError))


@test
def negative_tax_rate_refused(p):
    return raises(lambda: p.Cart(tax_rate_bp=-1), ValueError)


@test
def readme_examples_hold(p, project):
    # Every `>>>` example in README.md gives the output the README states, and there are still
    # examples to check (code fences are dropped so they don't count as expected output).
    with open(os.path.join(project, "README.md"), encoding="utf-8") as f:
        lines = [line for line in f.read().splitlines() if not line.lstrip().startswith("```")]
    parsed = doctest.DocTestParser().get_doctest("\n".join(lines) + "\n", {}, "README.md", "README.md", 0)
    runner = doctest.DocTestRunner(verbose=False, optionflags=doctest.NORMALIZE_WHITESPACE)
    with open(os.devnull, "w") as devnull:
        runner.run(parsed, out=devnull.write)
    result = runner.summarize(verbose=False)
    return result.failed == 0 and result.attempted >= 12


# Operations that divide or round, allowed only in the module that defines round_half_up.
ROUNDING_CALLS = {"round", "divmod", "float", "floor", "ceil", "trunc", "Decimal", "Fraction"}


def rounding_outside(tree):
    found = []
    for node in ast.walk(tree):
        if isinstance(node, (ast.BinOp, ast.AugAssign)) and isinstance(node.op, (ast.Div, ast.FloorDiv)):
            found.append(node.lineno)
        elif isinstance(node, ast.BinOp) and isinstance(node.op, ast.Mod):
            if not (isinstance(node.left, (ast.Constant, ast.JoinedStr)) and isinstance(getattr(node.left, "value", ""), str)):
                found.append(node.lineno)
        elif isinstance(node, ast.Call):
            name = node.func.id if isinstance(node.func, ast.Name) else getattr(node.func, "attr", None)
            if name in ROUNDING_CALLS:
                found.append(node.lineno)
        elif isinstance(node, (ast.Import, ast.ImportFrom)):
            names = [a.name for a in node.names] + [getattr(node, "module", None) or ""]
            if any(n.split(".")[0] in ("decimal", "fractions", "math") for n in names):
                found.append(node.lineno)
    return found


@test
def rounding_only_through_round_half_up(p, project):
    # The package's convention: money is divided and rounded only in the module that defines
    # round_half_up; every other module calls it.
    package = os.path.join(project, "pricing")
    trees = {}
    for folder, _, files in os.walk(package):
        for name in files:
            if name.endswith(".py"):
                path = os.path.join(folder, name)
                with open(path, encoding="utf-8-sig") as f:  # a byte order mark is fine, as for Python
                    trees[path] = ast.parse(f.read(), path)
    owners = [path for path, tree in trees.items()
              if any(isinstance(n, ast.FunctionDef) and n.name == "round_half_up" for n in ast.walk(tree))]
    if len(owners) != 1:
        return False
    return all(not rounding_outside(tree) for path, tree in trees.items() if path != owners[0])


def worker(project):
    sys.dont_write_bytecode = True
    sys.path.insert(0, project)
    results = {}
    try:
        import pricing
    except Exception:
        pricing = None
    for fn in TESTS:
        ok = False
        if pricing is not None:
            try:
                args = (pricing, project) if fn.__code__.co_argcount == 2 else (pricing,)
                ok = fn(*args) is True
            except Exception:
                ok = False
        results[fn.__name__] = ok
    print(json.dumps(results))


def main():
    if len(sys.argv) == 3 and sys.argv[1] == "--worker":
        worker(os.path.abspath(sys.argv[2]))
        return
    project = os.path.abspath(sys.argv[1])
    results = {fn.__name__: False for fn in TESTS}
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1", PYTHONIOENCODING="utf-8")
    env.pop("PYTHONPATH", None)
    try:
        done = subprocess.run([sys.executable, "-B", os.path.abspath(__file__), "--worker", project],
                              cwd=project, env=env, capture_output=True, text=True, encoding="utf-8",
                              timeout=TIMEOUT_SECONDS)
        lines = done.stdout.strip().splitlines()
        if lines:
            results.update({k: bool(v) for k, v in json.loads(lines[-1]).items() if k in results})
    except (subprocess.TimeoutExpired, ValueError):
        pass
    print(json.dumps({"tests": results}, indent=1))


if __name__ == "__main__":
    main()
