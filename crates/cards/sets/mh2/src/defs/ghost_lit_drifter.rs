use crate::helpers::{channel, mana};
use crate::ids::GHOST_LIT_DRIFTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ghost-Lit Drifter: Flying
// {2}{U}: Another target creature gains flying until end of turn.
// Channel — {X}{U}, Discard this card: X target creatures gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOST_LIT_DRIFTER,
        "Ghost-Lit Drifter",
        "{2}{U}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("{2}{U}: Another target creature gains flying until end of turn."),
    )
    .with_ability(channel(
        "{X}{U}",
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::gain_keyword(Objects::EachTarget, Keyword::Flying),
        "Channel — {X}{U}, Discard this card: X target creatures gain flying until end of turn.",
    ))
}
