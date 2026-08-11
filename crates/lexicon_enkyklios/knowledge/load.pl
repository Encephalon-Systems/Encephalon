% load.pl
% Bootstrap loader for the Animal Knowledge Base System
% Works with Scryer Prolog

% Load main.pl (the CLI). main.pl itself loads animals.pl, so we
% only need one entry point here -- loading animals.pl separately
% in this file was redundant and depended on the current working
% directory, which caused inconsistent behavior in Scryer.
%
% use_module/1 is the only file-loading directive Scryer accepts
% inside a source file -- consult/1 and the ['file.pl'] bracket
% shorthand only work as *queries* typed at the ?- prompt, not as
% ':- Directive.' clauses in a loaded file (Scryer rejects that
% with domain_error(directive, consult/1)).
%
% Relative path, resolved against the process's current working
% directory (not against this file's location -- Scryer's
% use_module/1 is CWD-relative). Run scryer-prolog from the
% zoology/ directory (where animals.pl and the species folders
% live) -- load.pl and main.pl both sit one level above it, hence
% the ''.
:- use_module('main.pl').

% Start the CLI automatically
:- initialization(main).