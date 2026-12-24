use crate::helpers::*;
use crate::ids::ZODIARK_UMBRAL_GOD;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Zodiark, Umbral God: Indestructible
// When Zodiark enters, each player sacrifices half the non-God creatures they control of their choice, rounded down.
// Whenever a player sacrifices another creature, put a +1/+1 counter on Zodiark.
pub fn card() -> CardDefinition {
    let non_god_creatures = || ObjectFilter::creature().not_subtype("God");
    CardDefinition::creature(
        ZODIARK_UMBRAL_GOD,
        "Zodiark, Umbral God",
        "{B}{B}{B}{B}{B}",
        &["God"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Indestructible])
    .with_ability(
        Ability::when_enters(Effect::PlayerSacrifices {
            // Rule 101.4: each player chooses in turn order, then all of them
            // are sacrificed at once; each one's count is their own.
            player: PlayerRef::EachPlayer,
            filter: non_god_creatures(),
            count: Amount::Half {
                of: Box::new(count(non_god_creatures().controlled_by_that_player())),
                round_up: false,
            },
        })
        .with_text("When Zodiark enters, each player sacrifices half the non-God creatures they control of their choice, rounded down."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::creature().other()),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever a player sacrifices another creature, put a +1/+1 counter on Zodiark."),
    )
}
