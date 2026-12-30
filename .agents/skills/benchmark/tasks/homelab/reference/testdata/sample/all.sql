--
-- PostgreSQL database cluster dump (sample data for trying out the backup scripts)
--

SET default_transaction_read_only = off;
SET client_encoding = 'UTF8';

CREATE TABLE public.notes (id integer PRIMARY KEY, author text NOT NULL, body text NOT NULL);

COPY public.notes (id, author, body) FROM stdin;
1	marta	wiki retention grafana cron grafana retention
2	farid	certificate backup disk cron host nginx backup gitea wiki retention retention
3	chloé	wiki wiki wiki certificate cron drill disk backup retention backup disk gitea
4	ana	retention disk cron wiki certificate wiki grafana backup grafana retention
5	ana	gitea host grafana cron wiki certificate gitea wiki
6	jonas	host restore wiki cron restore retention host
7	jonas	host retention wiki backup retention gitea certificate gitea disk wiki
8	chloé	disk restore certificate
9	farid	certificate drill cron gitea backup grafana grafana backup host drill retention
10	ana	restore retention grafana restore restore drill disk host wiki gitea
11	marta	host disk restore host host cron wiki retention retention gitea nginx
12	jonas	retention drill backup restore host disk nginx
13	chloé	nginx grafana restore retention drill nginx retention backup backup grafana grafana host
14	farid	nginx host nginx restore retention nginx retention cron restore nginx
15	chloé	cron certificate drill host certificate gitea disk wiki backup drill cron drill
16	ana	nginx certificate certificate cron drill certificate
17	chloé	backup disk nginx disk
18	marta	wiki restore host drill restore backup cron
19	marta	backup gitea wiki restore
20	jonas	cron backup cron cron host
21	chloé	retention wiki cron restore host retention nginx certificate cron grafana
22	chloé	grafana wiki disk wiki
23	farid	gitea host wiki retention
24	chloé	certificate retention restore gitea nginx certificate wiki
25	chloé	disk cron retention drill
26	chloé	restore cron host disk
27	ana	wiki retention retention host host cron host gitea cron wiki wiki
28	ana	wiki disk grafana retention
29	marta	host wiki host nginx retention backup
30	chloé	retention backup restore backup
31	jonas	grafana restore gitea host disk disk gitea drill disk backup cron certificate
32	ana	nginx gitea restore host certificate backup
33	farid	host wiki certificate disk host host
34	ana	host drill nginx wiki retention cron nginx backup
35	farid	grafana cron gitea host gitea drill cron
36	jonas	restore nginx drill restore nginx restore retention
37	ana	wiki gitea host drill gitea
38	marta	restore gitea wiki restore
39	ana	grafana drill disk cron gitea backup
40	ana	certificate certificate drill cron drill grafana
41	marta	wiki wiki grafana host grafana host host nginx retention nginx
42	jonas	nginx grafana drill grafana grafana retention restore cron drill certificate
43	ana	retention cron retention backup disk wiki backup restore wiki disk cron
44	ana	disk restore disk
45	farid	gitea cron host backup retention host grafana drill backup
46	jonas	restore grafana restore certificate
47	marta	grafana gitea host retention disk restore
48	jonas	backup nginx gitea gitea backup certificate grafana gitea wiki host
49	ana	grafana cron backup wiki certificate
50	ana	disk host gitea disk
51	farid	wiki backup cron gitea host grafana cron gitea
52	farid	cron cron host grafana nginx
53	ana	drill backup drill wiki certificate wiki
54	chloé	nginx drill grafana wiki grafana nginx host
55	chloé	host backup gitea wiki
56	marta	host host certificate certificate retention wiki
57	chloé	nginx nginx backup
58	ana	gitea cron drill backup gitea restore nginx disk certificate
59	marta	backup gitea drill nginx grafana host certificate
60	chloé	retention restore retention
61	ana	host cron host cron
62	ana	host cron backup certificate restore grafana
63	chloé	restore retention grafana
64	ana	wiki nginx wiki disk gitea certificate gitea
65	chloé	restore certificate restore host restore host grafana backup cron disk gitea
66	marta	certificate gitea restore cron nginx drill wiki backup grafana
67	chloé	grafana grafana gitea cron host certificate grafana drill
68	jonas	gitea drill gitea host disk grafana grafana grafana retention certificate disk grafana
69	farid	disk backup drill cron certificate certificate grafana nginx
70	ana	host grafana wiki disk disk
71	chloé	wiki disk retention host certificate restore drill retention disk disk certificate wiki
72	ana	backup gitea certificate cron grafana host retention restore
73	farid	gitea host certificate host drill
74	ana	host wiki restore wiki disk wiki drill disk wiki certificate wiki cron
75	jonas	restore nginx host disk backup nginx nginx gitea grafana disk disk nginx
76	ana	disk cron drill backup grafana grafana
77	marta	restore restore backup
78	farid	host wiki restore cron restore host wiki certificate wiki gitea restore
79	ana	gitea cron disk backup wiki gitea drill retention
80	marta	cron backup backup restore cron host nginx nginx nginx drill cron drill
81	farid	restore certificate backup disk disk host gitea wiki nginx
82	jonas	host host certificate retention nginx restore cron
83	farid	host disk certificate cron host
84	jonas	retention backup cron certificate nginx
85	marta	disk host disk retention cron grafana disk cron
86	chloé	cron host certificate nginx grafana wiki cron host drill
87	marta	grafana host restore restore backup host nginx nginx
88	jonas	nginx cron drill gitea wiki retention wiki
89	jonas	wiki drill nginx backup host backup nginx cron
90	marta	host backup certificate gitea wiki cron restore wiki
91	marta	grafana backup grafana gitea certificate retention certificate disk nginx
92	chloé	cron cron certificate cron host
93	chloé	drill grafana drill cron disk drill host nginx certificate retention
94	jonas	backup grafana wiki
95	marta	retention retention backup grafana nginx drill cron nginx backup host drill
96	marta	wiki cron disk drill certificate drill nginx drill host certificate nginx
97	marta	restore grafana grafana host cron gitea certificate gitea restore backup retention
98	ana	cron grafana wiki host
99	marta	wiki cron nginx restore drill restore wiki nginx
100	farid	grafana grafana backup
101	marta	wiki grafana host wiki cron backup
102	jonas	certificate retention certificate host host
103	ana	backup nginx disk retention
104	farid	wiki drill certificate certificate certificate cron disk cron cron
105	marta	disk nginx restore restore restore cron nginx gitea retention retention nginx restore
106	chloé	certificate certificate restore retention cron
107	jonas	cron cron certificate gitea restore nginx cron restore certificate wiki
108	chloé	backup restore gitea restore certificate retention host drill disk
109	chloé	host restore grafana grafana restore gitea certificate drill wiki host host drill
110	chloé	restore drill grafana gitea cron certificate backup drill gitea drill
111	chloé	cron retention backup backup
112	jonas	backup host gitea retention restore
113	jonas	drill wiki wiki backup wiki gitea nginx backup drill retention nginx certificate
114	ana	gitea cron cron
115	jonas	retention gitea gitea gitea disk grafana
116	farid	cron cron retention drill certificate wiki backup grafana restore cron wiki
117	jonas	wiki host backup drill grafana disk grafana backup retention cron wiki
118	farid	restore drill drill
119	ana	wiki host nginx
120	chloé	wiki disk nginx gitea retention
121	jonas	certificate host wiki gitea wiki wiki nginx
122	farid	certificate certificate disk grafana nginx host gitea retention nginx restore
123	ana	retention wiki grafana restore certificate cron cron gitea drill
124	chloé	nginx drill host nginx backup drill disk retention cron
125	marta	grafana restore drill host nginx drill
126	ana	certificate gitea grafana cron cron backup restore wiki
127	farid	wiki retention retention backup drill restore nginx certificate disk
128	ana	certificate gitea retention grafana retention cron retention
129	ana	disk restore disk host wiki grafana disk grafana nginx gitea nginx disk
130	chloé	wiki backup certificate wiki grafana drill grafana cron wiki
131	farid	disk restore grafana
132	ana	drill disk gitea certificate nginx cron
133	chloé	disk wiki gitea nginx drill nginx backup disk drill
134	jonas	backup wiki retention cron restore disk host nginx drill backup disk gitea
135	farid	backup disk retention certificate
136	ana	host grafana drill certificate drill
137	marta	host drill gitea retention wiki
138	jonas	retention drill disk restore cron certificate drill host
139	ana	grafana backup retention certificate restore cron cron certificate
140	farid	nginx drill wiki disk gitea
141	jonas	drill drill backup backup retention host backup drill grafana restore certificate host
142	chloé	host drill host gitea host backup
143	ana	disk nginx retention
144	marta	certificate restore host certificate gitea
145	ana	nginx drill disk retention backup gitea gitea
146	chloé	gitea gitea certificate backup
147	marta	drill cron certificate
148	farid	backup wiki nginx
149	marta	host nginx drill nginx restore gitea grafana drill wiki wiki certificate
150	marta	drill grafana backup retention grafana nginx host backup
151	farid	drill nginx restore wiki drill nginx retention gitea disk host gitea cron
152	ana	retention grafana gitea nginx grafana backup restore backup cron gitea gitea cron
153	chloé	retention certificate drill cron
154	farid	nginx grafana cron grafana restore disk wiki cron drill host cron
155	ana	nginx grafana certificate retention backup wiki
156	jonas	gitea backup wiki retention
157	marta	retention wiki grafana host grafana
158	marta	retention grafana restore restore host retention retention retention
159	farid	grafana gitea grafana retention
160	ana	restore restore retention host grafana
161	ana	grafana drill certificate backup drill
162	marta	grafana gitea certificate cron drill drill
163	chloé	host gitea drill restore retention grafana restore wiki wiki host gitea retention
164	chloé	backup retention certificate
165	jonas	wiki certificate drill nginx wiki backup gitea
166	ana	cron gitea grafana drill restore wiki wiki nginx
167	farid	wiki host gitea gitea grafana drill
168	jonas	wiki drill disk drill retention host
169	marta	wiki retention host nginx restore nginx restore
170	chloé	nginx backup drill host restore wiki grafana cron host restore
171	marta	backup gitea drill disk disk cron wiki retention retention disk host disk
172	ana	gitea grafana retention restore grafana gitea host wiki disk gitea wiki drill
173	chloé	wiki wiki restore disk cron
174	chloé	certificate nginx host drill certificate grafana cron drill gitea gitea gitea grafana
175	marta	retention retention wiki restore
176	jonas	retention grafana drill restore retention gitea cron
177	chloé	restore gitea grafana nginx cron gitea retention gitea disk gitea
178	jonas	retention drill cron
179	ana	certificate cron nginx drill cron cron grafana cron restore drill wiki nginx
180	farid	drill grafana backup gitea nginx restore restore gitea nginx grafana grafana drill
181	chloé	retention gitea grafana host nginx backup certificate gitea cron retention wiki
182	farid	backup certificate host backup host disk restore disk nginx drill retention
183	jonas	drill disk restore cron wiki retention disk
184	jonas	retention cron retention gitea cron nginx drill
185	farid	certificate certificate drill restore
186	chloé	gitea restore restore host backup grafana restore wiki backup restore grafana cron
187	chloé	retention restore gitea wiki restore host
188	chloé	certificate nginx disk grafana drill grafana host
189	chloé	backup backup cron drill wiki host certificate restore gitea
190	jonas	drill cron host host gitea restore
191	jonas	restore disk retention disk cron drill
192	marta	nginx retention gitea restore backup nginx certificate nginx retention
193	jonas	drill wiki grafana nginx disk gitea certificate grafana host nginx backup gitea
194	jonas	wiki wiki disk host wiki retention retention disk host wiki
195	jonas	retention backup wiki backup disk host host wiki disk
196	marta	certificate certificate host gitea
197	marta	certificate nginx cron drill
198	ana	nginx host host retention wiki cron drill disk disk grafana host
199	ana	wiki retention cron certificate drill disk backup retention
200	marta	host nginx host nginx host restore nginx drill retention certificate
\.

-- PostgreSQL database cluster dump complete
