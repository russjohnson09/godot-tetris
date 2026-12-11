I think batching might be good? Right now my workflow is simply add a task to BOT_TASKS.MD and through the github action .github\workflows\opencode-implement.yml trigger opencode to work on this and then I commit it in that same job and push it up.


As the project gets bigger there are going to be requests that I know will be isolated and are unlikely to run into conflicts. These are the types of jobs that can be backgrounded and don't need completion in under 1 hour.

The only way to communicate results back that I have now is through the git repo itself, but communicating via slack or discord with a markdown file or a zip would work for things like research that don't need to be fed back into the repo.

Editing the https://github.com/russjohnson09/godot-tetris/wiki may also be a good option or https://github.com/russjohnson09/godot-tetris/issues might be best. I think issues might actually be best for research. They are probably flexible enough with markdown that graphs, images, other visuals can be included. Nice formatting and links to specific pieces of code.


Give me some example code that can use opencode to batch questions and have the results make there way into github issues.


# Summary
TODO - provide some next steps.