"""ISBN-13 numbers. The shop stores them as 13 digits, without hyphens or spaces."""


def normalize(text):
    """'978-0-261-10221-7' -> '9780261102217'. Hyphens and spaces are allowed and dropped.

    Raises ValueError unless the rest is 13 digits with a correct ISBN-13 check digit.
    """
    digits = text.replace("-", "").replace(" ", "")
    if len(digits) != 13 or not digits.isdigit():
        raise ValueError("invalid ISBN %r: an ISBN-13 has 13 digits" % text)
    if check_digit(digits[:12]) != int(digits[12]):
        raise ValueError("invalid ISBN %r: wrong check digit" % text)
    return digits


def check_digit(first_twelve):
    """The ISBN-13 check digit for the first 12 digits."""
    total = sum(int(d) * (1 if i % 2 == 0 else 3) for i, d in enumerate(first_twelve))
    return (10 - total % 10) % 10
