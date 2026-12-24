use crate::helpers::*;
use crate::ids::SKITHIRYX_THE_BLIGHT_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Skithiryx, the Blight Dragon: Flying
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// {B}: Skithiryx gains haste until end of turn.
// {B}{B}: Regenerate Skithiryx.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKITHIRYX_THE_BLIGHT_DRAGON,
        "Skithiryx, the Blight Dragon",
        "{3}{B}{B}",
        &["Phyrexian", "Dragon", "Skeleton"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Infect])
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Haste),
        )
        .with_text("{B}: Skithiryx gains haste until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{B}{B}: Regenerate Skithiryx."),
    )
}
