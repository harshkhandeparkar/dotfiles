-- XWayland Video Bridge Rules (Disabling animation/focus effects)
hl.window_rule({
    name = "Disable xwayland videobridge animations",
    match = { class = "^(xwaylandvideobridge)$" },
    no_anim = true
})
hl.window_rule({
    name = "Disable xwayland videobridge focus",
    match = { class = "^(xwaylandvideobridge)$" },
    no_focus = true
})

-- Window Specific Rules
hl.window_rule({
    name = "No initial focus for thunderbird (class)",
    match = { class = "thunderbird" },
    no_initial_focus = true
})

hl.window_rule({
    name = "No initial focus for Discord (class) - 1",
    match = { class = "[Dd]iscord" },
    no_initial_focus = true
})
hl.window_rule({
    name = "Focus on active for Discord (class)",
    match = { class = "[Dd]iscord" },
    focus_on_activate = false
})
hl.window_rule({
    name = "Workspace 2 for Discord",
    match = { class = "[Dd]iscord" },
    workspace = 2
})

hl.window_rule({
    name = "No initial focus for Slack",
    match = { class = "[Ss]lack" },
    no_initial_focus = true
})
hl.window_rule({
    name = "Workspace 2 for Slack",
    match = { class = "[Ss]lack" },
    workspace = 2
})

-- Obsidian Rule
hl.window_rule({
    name = "No initial focus for obsidian",
    match = { class = "[Oo]bsidian" },
    no_initial_focus = true
})

-- Pinentry focus fix
hl.window_rule({
    name = "Pinentry focus lock",
    match = { class = "(pinentry-)(.*)" },
    stay_focused = true
})
