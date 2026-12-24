use crate::helpers::*;
use crate::ids::WAR_SPIKE_CHANGELING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// War-Spike Changeling: Changeling (This card is every creature type.)
// {R}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAR_SPIKE_CHANGELING,
        "War-Spike Changeling",
        "{3}{R}",
        &["Shapeshifter"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Changeling])
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{R}: This creature gains first strike until end of turn."),
    )
}
