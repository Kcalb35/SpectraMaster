export function AboutPage() {
  return (
    <article className="max-w-3xl space-y-8 text-sm leading-relaxed text-zinc-700">
      <section className="space-y-3">
        <h1 className="text-xl font-semibold tracking-tight text-zinc-900">
          关于本项目
        </h1>
        <p>
          本项目旨在为化学系《高等有机化学——波谱分析》课程建立配套习题库。在
          2020–2021 冬学期，开发者选修了《波谱分析》课程。在准备期末考试之际，
          产生了编写考试复习题的想法，遂与各位贡献者一同收集了大部分课堂习题，
          并查阅资料逐一给出习题解(秘)析(籍)，形成了 SpectraMaster
          的初稿。随后完成网站建设，通过索引查找课程范围内的习题与答案，共享给
          今后每一届选修《波谱分析》的学弟学妹们——祝愿人人成为“解谱小专家”。
        </p>
        <p>
          由贡献者编写部分的许可遵循{" "}
          <a
            href="https://creativecommons.org/licenses/by-nc-sa/4.0/deed.zh"
            target="_blank"
            rel="noreferrer"
            className="text-zinc-900 underline underline-offset-2 hover:text-zinc-600"
          >
            CC-BY-NC-SA 4.0
          </a>
          ，其他部分的版权归各自的作者。资料仅供参考，请自行判断其正确性与适用性。
        </p>
        <p className="text-right text-zinc-500">
          —— 你们的开发者学长 ヾ(ｏ･ω･)ﾉ
        </p>
      </section>

      <section className="space-y-2 border-t border-zinc-200 pt-6">
        <h2 className="text-base font-semibold text-zinc-900">检索说明</h2>
        <ul className="list-disc space-y-1.5 pl-5">
          <li>
            <strong>分子式检索</strong>：支持直接输入分子式（如{" "}
            <code className="rounded bg-zinc-100 px-1 py-0.5 text-xs">
              C7H14O
            </code>{" "}
            或小写{" "}
            <code className="rounded bg-zinc-100 px-1 py-0.5 text-xs">
              c6h5cl
            </code>
            ），也可展开“按 11 种元素精确输入”逐项填写。
          </li>
          <li>
            <strong>离子峰检索</strong>：支持单个质荷比（如{" "}
            <code className="rounded bg-zinc-100 px-1 py-0.5 text-xs">72</code>
            ）或区间（如{" "}
            <code className="rounded bg-zinc-100 px-1 py-0.5 text-xs">
              70-75
            </code>
            ）。
          </li>
          <li>
            <strong>关键词检索</strong>：可搜化合物名称、官能团、特征峰或{" "}
            <code className="rounded bg-zinc-100 px-1 py-0.5 text-xs">#题号</code>
            。
          </li>
          <li>
            <strong>谱图放大</strong>：在详情页点击任意谱图即可进入全屏灯箱，
            支持滚轮缩放、拖拽移动与键盘左右切换。
          </li>
        </ul>
      </section>

      <section className="space-y-2 border-t border-zinc-200 pt-6">
        <h2 className="text-base font-semibold text-zinc-900">贡献列表</h2>
        <p>
          <span className="font-medium text-zinc-900">内容：</span>
          璜磊、洪子宸、何易城、许浩锋、黄晨舟、赵政杰、吴昱彤、沈银琳、王承志、
          牟凯豪、金元甲、李心愉、钱璞凡、李嘉祺、郑家瑜、李俊逸、周弋渤（按时间顺序）
        </p>
        <p>
          <span className="font-medium text-zinc-900">技术：</span>璜磊
        </p>
      </section>

      <section className="space-y-2 border-t border-zinc-200 pt-6">
        <h2 className="text-base font-semibold text-zinc-900">联系与维护</h2>
        <p>
          如有疑问或发现题目错误，欢迎通过 QQ{" "}
          <span className="tabular-nums text-zinc-900">1163416056</span>{" "}
          联系我们，或前往{" "}
          <a
            href="https://github.com/Kcalb35/SpectraMaster"
            target="_blank"
            rel="noreferrer"
            className="text-zinc-900 underline underline-offset-2 hover:text-zinc-600"
          >
            GitHub 仓库
          </a>{" "}
          反馈。
        </p>
      </section>
    </article>
  );
}
