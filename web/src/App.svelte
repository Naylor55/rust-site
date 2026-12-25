<script>
  import { route, startRouter } from "./lib/router.js";
  import Header from "./components/Header.svelte";
  import Footer from "./components/Footer.svelte";
  import Home from "./pages/Home.svelte";
  import Resources from "./pages/Resources.svelte";
  import News from "./pages/News.svelte";
  import NewsDetail from "./pages/NewsDetail.svelte";
  import Blog from "./pages/Blog.svelte";
  import BlogDetail from "./pages/BlogDetail.svelte";
  import Events from "./pages/Events.svelte";
  import EventsDetail from "./pages/EventsDetail.svelte";
  import Recruitment from "./pages/Recruitment.svelte";
  import RecruitmentDetail from "./pages/RecruitmentDetail.svelte";

  startRouter();
  const [head, id] = $derived($route.parts);
  const Page = $derived(
    !head
      ? Home
      : head === "resources"
        ? Resources
        : head === "news"
          ? id
            ? NewsDetail
            : News
          : head === "blog"
            ? id
              ? BlogDetail
              : Blog
            : head === "events"
              ? id
                ? EventsDetail
                : Events
              : head === "recruitment"
                ? id
                  ? RecruitmentDetail
                  : Recruitment
                : Home
  );
</script>

<div class="flex min-h-screen flex-col">
  <Header />
  <main class="flex-1">
    <Page {id} />
  </main>
  <Footer />
</div>
