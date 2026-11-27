/* 仅用于生成产品展示截图：拦截 Tauri IPC，返回合成演示数据。
   不读取、不写回任何真实用户数据。 */
(function () {
  const DEMO_WORDS = [
    {
      id: 1, word: "curriculum", phoneticUk: "/kəˈrɪkjələm/", phoneticUs: "",
      meanings: [{ pos: "n.", meaning: "课程；全部课程" }],
      examples: [{ en: "The school has revised its curriculum to include more practical subjects.", zh: "学校修订了课程设置，加入了更多实用科目。" }],
      status: "known", favorite: true, chapterId: 1, chapterTitle: "Unit 01", bookTitle: "雅思核心词汇"
    },
    {
      id: 2, word: "pedagogy", phoneticUk: "/ˈpedəɡɒdʒi/", phoneticUs: "",
      meanings: [{ pos: "n.", meaning: "教学法；教育学" }],
      examples: [{ en: "Modern pedagogy encourages students to learn through discussion.", zh: "现代教学法鼓励学生通过讨论来学习。" }],
      status: "known", favorite: false, chapterId: 1, chapterTitle: "Unit 01", bookTitle: "雅思核心词汇"
    },
    {
      id: 3, word: "syllabus", phoneticUk: "/ˈsɪləbəs/", phoneticUs: "",
      meanings: [{ pos: "n.", meaning: "教学大纲；课程提纲" }],
      examples: [{ en: "The syllabus lists all the topics we will cover this term.", zh: "教学大纲列出了本学期要讲的所有主题。" }],
      status: "fuzzy", favorite: false, chapterId: 1, chapterTitle: "Unit 01", bookTitle: "雅思核心词汇"
    },
    {
      id: 4, word: "hypothesis", phoneticUk: "/haɪˈpɒθəsɪs/", phoneticUs: "",
      meanings: [{ pos: "n.", meaning: "假设；假说" }],
      examples: [{ en: "The results supported the original hypothesis.", zh: "结果支持了最初的假设。" }],
      status: "unknown", favorite: false, chapterId: 1, chapterTitle: "Unit 01", bookTitle: "雅思核心词汇"
    },
    {
      id: 5, word: "sustainable", phoneticUk: "/səˈsteɪnəbl/", phoneticUs: "",
      meanings: [{ pos: "adj.", meaning: "可持续的；能维持的" }],
      examples: [{ en: "The city is investing in sustainable transport.", zh: "这座城市正在投资可持续交通。" }],
      status: "known", favorite: false, chapterId: 1, chapterTitle: "Unit 01", bookTitle: "雅思核心词汇"
    },
    {
      id: 6, word: "phenomenon", phoneticUk: "/fəˈnɒmɪnən/", phoneticUs: "",
      meanings: [{ pos: "n.", meaning: "现象；非凡的人（或事物）" }],
      examples: [{ en: "Migration is a global phenomenon.", zh: "迁徙是一个全球性的现象。" }],
      status: "fuzzy", favorite: false, chapterId: 1, chapterTitle: "Unit 01", bookTitle: "雅思核心词汇"
    },
    {
      id: 7, word: "collaborate", phoneticUk: "/kəˈlæbəreɪt/", phoneticUs: "",
      meanings: [{ pos: "v.", meaning: "合作；协作" }],
      examples: [{ en: "The two teams collaborated on the survey.", zh: "两个团队合作完成了这项调查。" }],
      status: "unknown", favorite: false, chapterId: 1, chapterTitle: "Unit 01", bookTitle: "雅思核心词汇"
    },
    {
      id: 8, word: "criterion", phoneticUk: "/kraɪˈtɪəriən/", phoneticUs: "",
      meanings: [{ pos: "n.", meaning: "标准；准则" }],
      examples: [{ en: "Cost was not the main criterion for the decision.", zh: "成本不是这个决定的主要标准。" }],
      status: "known", favorite: false, chapterId: 1, chapterTitle: "Unit 01", bookTitle: "雅思核心词汇"
    }
  ];

  const PASSAGE_PARAS = [
    "Between 1908 and 1924, Gwendoline and Margaret Davies amassed one of the largest collections of late-nineteenth and early-twentieth-century French paintings in Britain. Their grandfather had made a fortune from coal mining and transportation businesses, and the sisters grew up with a strong sense of social responsibility.",
    "Their education was designed to give them an interest in activities such as collecting art. A governess took them on trips to galleries in London and on the continent, and they kept careful notes about the works they saw. Those early journals show a preference for Old Master paintings, which were, however, expensive to buy.",
    "Their first purchases were safe, popular works. The Impressionist canvases that followed recorded places in Venice and the south of France. During the First World War the sisters worked with a canteen for soldiers, and the experience changed how they thought about the collection they were building.",
    "Critics did not regard them as typical collectors. The sisters lived in isolation in the countryside and did not have the advisers that most wealthy buyers relied upon. Even so, their gifts transformed several public galleries, and the paintings remain on view today."
  ];

  const PASSAGE_SECTIONS = [
    {
      range: "1-5", numbers: [1, 2, 3, 4, 5], type: "tfng", control: "chips", letters: null,
      instruction: "Do the following statements agree with the information given in Reading Passage 1?",
      hint: "", refs: ["In boxes 1-5 on your answer sheet, write"],
      notes: [],
      items: [
        { n: 1, text: "The Davies sisters' childhood influenced the way they decided to use their wealth." },
        { n: 2, text: "The paintings by Old Masters in the collection were purchased from a gallery in France." },
        { n: 3, text: "The sisters' adviser opposed their decision to buy French Impressionist art." },
        { n: 4, text: "The exhibition of Cézanne paintings at the Bath gallery was very popular with the public." },
        { n: 5, text: "The Davies sisters bought Impressionist art at a time when very few people were doing so." }
      ],
      endings: []
    },
    {
      range: "6-8", numbers: [6, 7, 8], type: "fill", control: "input", letters: null,
      instruction: "Complete the notes below.",
      hint: "Choose ONE WORD ONLY from the passage for each answer.",
      refs: ["Write your answers in boxes 6-8 on your answer sheet."],
      notes: ["Gwendoline and Margaret Davies", "Family and early life",
              "- their grandfather's wealth came from 6 ___ and transportation businesses",
              "The sisters as collectors", "- their early purchases showed they liked 7 ___ paintings",
              "Impact of the First World War", "- they worked with a 8 ___ for soldiers in France"],
      items: [], endings: []
    },
    {
      range: "9-11", numbers: [9, 10, 11], type: "letter", control: "options", letters: "ABCD",
      instruction: "Choose the correct letter, A, B, C or D.",
      hint: "Write the correct letter in boxes 9-11 on your answer sheet.",
      refs: [], notes: [],
      items: [
        { n: 9, text: "What does the writer suggest about the sisters' education?",
          options: [
            { letter: "A", text: "It was unusually formal for the period." },
            { letter: "B", text: "It was intended to develop an interest in the arts." },
            { letter: "C", text: "It was paid for by their grandfather." },
            { letter: "D", text: "It took place mostly abroad." }
          ] },
        { n: 10, text: "Why were Old Master paintings difficult for the sisters to acquire?",
          options: [
            { letter: "A", text: "They were in poor condition." },
            { letter: "B", text: "They were not sold privately." },
            { letter: "C", text: "They were too costly." },
            { letter: "D", text: "They were rarely exhibited." }
          ] },
        { n: 11, text: "What is said about the sisters' reputation as collectors?",
          options: [
            { letter: "A", text: "They were admired for their originality." },
            { letter: "B", text: "They were regarded as untypical." },
            { letter: "C", text: "They were criticised for buying abroad." },
            { letter: "D", text: "They were imitated by other collectors." }
          ] }
      ],
      endings: []
    }
  ];

  const PASSAGE = {
    id: "DEMO", test: 1, part: 1, title: "The Davies Sisters", wordCount: 728,
    paragraphs: PASSAGE_PARAS,
    sections: PASSAGE_SECTIONS,
    answers: { 1: "TRUE", 2: "NOT GIVEN", 3: "FALSE", 4: "NOT GIVEN", 5: "TRUE",
               6: "mining", 7: "Old Master", 8: "canteen", 9: "B", 10: "C", 11: "B" },
    eitherOrder: []
  };

  const DICT = {
    betweeen: "between", amassed: "amass", collections: "collection", paintings: "painting",
    sisters: "sister", businesses: "business", education: "education", activities: "activity",
    galleries: "gallery", notes: "note", journals: "journal", preference: "preference",
    expensive: "expensive", purchases: "purchase", impressionist: "Impressionist",
    recorded: "record", experienced: "experience", advisers: "adviser", galleries2: "gallery",
    between: "between", transformed: "transform", remain: "remain"
  };

  const STORIES = [
    { id: "a", title: "苏格拉底的最后一天", blurb: "雅典的春天，一场审判之后的第二件事", level: 3, stage: "classic", wordCount: 4200 },
    { id: "b", title: "张骞出使西域", blurb: "十三年，一个人把路走成了通途", level: 2, stage: "history", wordCount: 3800 },
    { id: "c", title: "项链", blurb: "一条借来的项链，换走了十年光阴", level: 2, stage: "fiction", wordCount: 2600 },
    { id: "d", title: "居里夫人与镭", blurb: "在棚屋里熬了四年，只为提取出那一克", level: 3, stage: "science", wordCount: 4100 },
    { id: "e", title: "苏轼在黄州", blurb: "被贬之后，他把日子过成了诗", level: 3, stage: "history", wordCount: 4500 }
  ];

  const STORY_BODY = [
    "公元前三百九十九年的春天，雅典的港口照常忙碌，城里却在等一场审判之后的第二件事——那个被判有罪的老人会怎样离开。",
    "他的朋友已经安排好了一切：船、钱、远方的一座城。夜里有人来劝他，说世人都会认为朋友们没有尽力，这是他们不能承受的名声。",
    "老人问了一个很朴素的问题：如果一个人一生都在说「该做的事就去做」，那么到了最后一步，他还有没有权利换一套说法？",
    "他没有走。第二天清晨，他像平常一样和来探望的人谈天，谈的仍是老题目：什么是公正，人为什么应当守约。",
    "日落之前，那杯东西被端了进来。他接过来，神情平静，先为在场的人祝了福，然后一饮而尽。",
    "在场的人大多哭了。他止住他们，说这件事本来就不该用眼泪来办。他走动了一会儿，等腿脚发沉，便躺下来，用最后一个动作示意：还欠人一只鸡，别忘了还。"
  ];

  const ZHIHU_ITEMS = [
    { rank: 1, title: "如何看待人工智能对教育行业的长期影响？", heat: "1284 万热度", url: "https://www.zhihu.com/question/000000" },
    { rank: 2, title: "长期坚持学一门语言，会给人带来哪些改变？", heat: "962 万热度", url: "https://www.zhihu.com/question/000001" },
    { rank: 3, title: "有哪些看似普通、实际非常有效的学习方法？", heat: "845 万热度", url: "https://www.zhihu.com/question/000002" },
    { rank: 4, title: "如何评价近年来的城市公共交通改革？", heat: "731 万热度", url: "https://www.zhihu.com/question/000003" },
    { rank: 5, title: "什么样的城市才算是「适合步行」的城市？", heat: "654 万热度", url: "https://www.zhihu.com/question/000004" },
    { rank: 6, title: "为什么很多人读不进长篇小说？", heat: "602 万热度", url: "https://www.zhihu.com/question/000005" },
    { rank: 7, title: "每天阅读一小时，一年后会有什么变化？", heat: "568 万热度", url: "https://www.zhihu.com/question/000006" },
    { rank: 8, title: "如何培养一个长期可持续的阅读习惯？", heat: "521 万热度", url: "https://www.zhihu.com/question/000007" }
  ];

  const STATS = {
    days: 42, mastered: 1268, booksStudied: 3, studySeconds: 138600,
    books: [
      { title: "雅思核心词汇", total: 3200, known: 986, percent: 31 },
      { title: "学术写作常用词", total: 1200, known: 212, percent: 18 },
      { title: "The Necklace", total: 420, known: 70, percent: 17 }
    ],
    daily: [
      { date: "11-20", mastered: 12 }, { date: "11-21", mastered: 9 },
      { date: "11-22", mastered: 14 }, { date: "11-23", mastered: 11 },
      { date: "11-24", mastered: 16 }, { date: "11-25", mastered: 13 },
      { date: "11-26", mastered: 8 }, { date: "11-27", mastered: 6 }
    ]
  };

  const LIBRARY = [
    { title: "雅思核心词汇", chapters: [
      { id: 1, title: "Unit 01", total: 60, known: 41 },
      { id: 2, title: "Unit 02", total: 60, known: 12 }
    ] },
    { title: "学术写作常用词", chapters: [
      { id: 3, title: "Chapter 01", total: 45, known: 8 }
    ] }
  ];

  const FAVORITES = [
    { word: "curriculum", phoneticUk: "/kəˈrɪkjələm/", source: "word",
      meanings: [{ pos: "n.", meaning: "课程；全部课程" }],
      examples: [{ en: "The school has revised its curriculum to include more practical subjects.", zh: "学校修订了课程设置，加入了更多实用科目。" }],
      bookTitle: "雅思核心词汇", chapterTitle: "Unit 01" },
    { word: "hypothesis", phoneticUk: "/haɪˈpɒθəsɪs/", source: "word",
      meanings: [{ pos: "n.", meaning: "假设；假说" }],
      examples: [{ en: "The results supported the original hypothesis.", zh: "结果支持了最初的假设。" }],
      bookTitle: "雅思核心词汇", chapterTitle: "Unit 01" },
    { word: "criterion", phoneticUk: "/kraɪˈtɪəriən/", source: "word",
      meanings: [{ pos: "n.", meaning: "标准；准则" }],
      examples: [{ en: "Cost was not the main criterion for the decision.", zh: "成本不是这个决定的主要标准。" }],
      bookTitle: "学术写作常用词", chapterTitle: "Chapter 01" },
    { word: "amass", phoneticUk: "/əˈmæs/", source: "story",
      meanings: [{ pos: "v.", meaning: "积累；积聚" }],
      examples: [{ en: "She amassed a fortune in shipping.", zh: "她靠航运积累了巨额财富。" }],
      bookTitle: "阅读文章生词", chapterTitle: "The Davies Sisters" },
    { word: "biogas", phoneticUk: "/ˈbaɪəʊɡæs/", source: "story",
      meanings: [{ pos: "n.", meaning: "生物气；沼气" }],
      examples: [{ en: "Villages use biogas for cooking.", zh: "村庄用沼气做饭。" }],
      bookTitle: "阅读文章生词", chapterTitle: "Cooking with biogas" }
  ];

  const QUIZ = {
    questions: DEMO_WORDS.slice(0, 5).map((w) => ({
      wordId: w.id, word: w.word, options: [w.meanings[0].meaning, "课程提纲", "假设；假说", "合作；协作"],
      answerIndex: 0
    }))
  };

  // 演示词条：点哪个词就返回对应释义（仅截图用）
  const LOOKUP = {
    between: { base: "between", phonetic: "/bɪˈtwiːn/", pos: "prep.", meaning: "在…之间；在…期间",
      examples: [{ en: "The shop is between the bank and the station.", zh: "那家店在银行和车站之间。" }] },
    amassed: { base: "amass", phonetic: "/əˈmæs/", pos: "v.", meaning: "积累；积聚",
      examples: [
        { en: "She amassed a fortune in shipping.", zh: "她靠航运积累了巨额财富。" },
        { en: "He amassed a large collection of maps.", zh: "他收集了大量地图。" }
      ] },
    collections: { base: "collection", phonetic: "/kəˈlekʃn/", pos: "n.", meaning: "收藏品；收集",
      examples: [{ en: "The gallery holds a fine collection of prints.", zh: "这家美术馆收藏了一批精美的版画。" }] },
    paintings: { base: "painting", phonetic: "/ˈpeɪntɪŋ/", pos: "n.", meaning: "绘画；油画",
      examples: [{ en: "The painting hangs in the main hall.", zh: "这幅画挂在大厅里。" }] },
    sisters: { base: "sister", phonetic: "/ˈsɪstə(r)/", pos: "n.", meaning: "姐妹",
      examples: [{ en: "She has two younger sisters.", zh: "她有两个妹妹。" }] },
    businesses: { base: "business", phonetic: "/ˈbɪznəs/", pos: "n.", meaning: "生意；企业",
      examples: [{ en: "Small businesses often struggle in their first year.", zh: "小企业常常在第一年很艰难。" }] },
    education: { base: "education", phonetic: "/ˌedʒuˈkeɪʃn/", pos: "n.", meaning: "教育；培养",
      examples: [{ en: "Education changes lives.", zh: "教育改变人生。" }] },
    galleries: { base: "gallery", phonetic: "/ˈɡæləri/", pos: "n.", meaning: "美术馆；画廊",
      examples: [{ en: "The city has several public galleries.", zh: "这座城市有几家公共美术馆。" }] },
    journals: { base: "journal", phonetic: "/ˈdʒɜːnl/", pos: "n.", meaning: "日记；期刊",
      examples: [{ en: "He kept a journal throughout the journey.", zh: "他在旅途中一直记日记。" }] },
    purchases: { base: "purchase", phonetic: "/ˈpɜːtʃəs/", pos: "n./v.", meaning: "购买；购置",
      examples: [{ en: "The museum made several important purchases.", zh: "博物馆完成了几笔重要的收购。" }] },
    advisors: { base: "adviser", phonetic: "/ədˈvaɪzə(r)/", pos: "n.", meaning: "顾问",
      examples: [{ en: "She relied on a trusted adviser.", zh: "她信任一位可靠的顾问。" }] },
    transformed: { base: "transform", phonetic: "/trænsˈfɔːm/", pos: "v.", meaning: "改变；转变",
      examples: [{ en: "The railway transformed the region.", zh: "铁路改变了这个地区。" }] }
  };

  function lookupDemo(word) {
    const key = String(word || "").toLowerCase().replace(/['’]s$/, "");
    const hit = LOOKUP[word] || LOOKUP[key] || LOOKUP[key.replace(/s$/, "")];
    if (!hit) {
      return {
        word: word, base: key, approx: false, phonetic: "", pos: "n.",
        meaning: "（演示词条）示例释义", examples: []
      };
    }
    return {
      word: word, base: hit.base, approx: false, phonetic: hit.phonetic,
      pos: hit.pos, meaning: hit.meaning, examples: hit.examples
    };
  }

  function respond(command, args) {
    switch (command) {
      case "words_library": return LIBRARY;
      case "words_config": return { dailyBook: "雅思核心词汇", dailyCount: 30 };
      case "words_today": return { items: DEMO_WORDS, reviewed: [1, 2, 5, 8] };
      case "words_stats": return STATS;
      case "words_daily_counts": return { counts: [] };
      case "words_list": return DEMO_WORDS;
      case "favorites_all": return FAVORITES;
      case "words_mastered_list": return DEMO_WORDS.slice(0, 3);
      case "words_quiz": return QUIZ;
      case "reading_list": return [PASSAGE];
      case "reading_resolve": return DICT;
      case "reading_lookup": return lookupDemo(args && args.word);
      case "books_list": return STORIES;
      case "book_load": return { id: "a", title: "苏格拉底的最后一天", paragraphs: STORY_BODY, glossary: [] };
      case "books_story_favorites": return [];
      case "stories_counts": return { unread: 42, total: 96 };
      case "stories_batch": return STORIES;
      case "story_load": return { id: "a", title: "苏格拉底的最后一天", body: STORY_BODY, by: "演示文稿" };
      case "story_related": return STORIES.slice(1);
      case "stories_replenish": return { ok: true };
      case "zhihu_hot": return { ok: true, stale: false, items: ZHIHU_ITEMS, error: null };
      case "zhihu_status": return { loggedIn: false, cookieCount: 0 };
      case "llm_config": return [
        { name: "本地 Ollama", baseUrl: "http://127.0.0.1:11434/v1", model: "demo-model", hasKey: false },
        { name: "OpenAI 兼容接口", baseUrl: "https://api.example.com/v1", model: "demo-model", hasKey: true }
      ];
      case "paths_info": return {
        dataDir: "C:\\Users\\Demo\\AppData\\Roaming\\com.example.slackcat",
        defaultDir: "C:\\Users\\Demo\\AppData\\Roaming\\com.example.slackcat",
        isCustom: false
      };
      default: return null;
    }
  }

  window.__TAURI__ = {
    core: {
      invoke: async (command, args) => respond(command, args)
    },
    event: { listen: async () => () => {} }
  };

  window.__SCREENSHOT_MODE__ = true;
})();