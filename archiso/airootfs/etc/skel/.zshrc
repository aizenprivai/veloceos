# VeloceOS 6.0 — Default Zsh Configuration
export PATH="$HOME/.local/bin:$HOME/.local/opt/antigravity:$HOME/.npm-global/bin:$HOME/.cargo/bin:$PATH"
export EDITOR="nvim"
export VISUAL="nvim"

# History
HISTFILE="$HOME/.zsh_history"
HISTSIZE=10000
SAVEHIST=10000
setopt APPEND_HISTORY SHARE_HISTORY HIST_IGNORE_DUPS HIST_IGNORE_SPACE

# Completions (includes /usr/share/zsh/site-functions/_veloce)
autoload -Uz compinit
compinit -C
zstyle ':completion:*' menu select
zstyle ':completion:*' matcher-list 'm:{a-z}={A-Za-z}'

# Arch Zsh plugins
[ -f /usr/share/zsh/plugins/zsh-autosuggestions/zsh-autosuggestions.zsh ] && \
    source /usr/share/zsh/plugins/zsh-autosuggestions/zsh-autosuggestions.zsh
[ -f /usr/share/zsh/plugins/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh ] && \
    source /usr/share/zsh/plugins/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh

# Modern CLI aliases
command -v eza >/dev/null 2>&1 && alias ls='eza --icons --group-directories-first' && alias ll='eza -la --icons --group-directories-first'
command -v bat >/dev/null 2>&1 && alias cat='bat --paging=never'
alias q='veloce'
alias qa='veloce ask'
alias qu='veloce update'
alias qd='veloce doctor'
alias qs='veloce snapshot'
alias install-veloceos='/usr/local/bin/veloce-install'
alias install-veloceos='/usr/local/bin/veloce-install'

# zoxide, fzf & Starship prompt
command -v zoxide >/dev/null 2>&1 && eval "$(zoxide init zsh)"
[ -f /usr/share/fzf/key-bindings.zsh ] && source /usr/share/fzf/key-bindings.zsh
[ -f /usr/share/fzf/completion.zsh ] && source /usr/share/fzf/completion.zsh
command -v starship >/dev/null 2>&1 && eval "$(starship init zsh)"
