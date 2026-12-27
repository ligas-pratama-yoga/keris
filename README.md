# Keris Indonesian's Blade : Forge your interface

Keris is a fast template engine built for web developer who wants
to learn GTK _the easy way_.

> _Status:_ It's still in early development.
> The syntax below is a proposed design and may change in the future.

## Why Keris?

Nahhh, this just an experimental build.

## Proposed syntax

```keris
<Adw.ApplicationWindow title="{{ title }}">
    <Gtk.Box orientation="vertical" spacing="12">
        <Adw.HeaderBar />

        @if (count(tasks) === 0)
            <Gtk.Label label="Nothing to do yet" />
        @else
            @foreach (tasks as task)
                <Gtk.Label label="{{ task.name }}" />
            @endforeach
        @endif

        <Gtk.Button label="Add task" @clicked="addTask" />
    </Gtk.Box>
</Adw.ApplicationWindow>
```

> Its not the final syntax! It will changed in the future for sure.

## Roadmap

- [x] Parse tags and attributes
- [ ] Create widgets from the tree/Renderer
- [ ] Handle interpolation `{{}}`
- [ ] `@if` and `@else` directives
- [ ] Signal binding
- [ ] Bringing treesitter power
- [ ] LSP
- [ ] Correct it with a linter
- [ ] Formatting the file with formatter
- [ ] Reusable components and layout
