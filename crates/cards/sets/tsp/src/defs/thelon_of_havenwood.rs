use crate::helpers::*;
use crate::ids::THELON_OF_HAVENWOOD;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Thelon of Havenwood: Each Fungus creature gets +1/+1 for each spore counter on it.
// {B}{G}, Exile a Fungus card from a graveyard: Put a spore counter on each Fungus on the battlefield.
pub fn card() -> CardDefinition {
    // Rule 611.3a: counted for each Fungus it affects.
    let spores = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::Counters(named("spore")),
    };
    CardDefinition::creature(
        THELON_OF_HAVENWOOD,
        "Thelon of Havenwood",
        "{G}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::creature().subtype("Fungus"),
        power: spores(),
        toughness: spores(),
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}{G}"),
                // Rule 118.3: from any player's graveyard.
                Cost::ExileMatching(ObjectFilter::card_in_graveyard().subtype("Fungus")),
            ],
            vec![],
            put_counters(
                Objects::Matching(ObjectFilter::permanent().subtype("Fungus")),
                named("spore"),
                1,
            ),
        )
        .with_text("{B}{G}, Exile a Fungus card from a graveyard: Put a spore counter on each Fungus on the battlefield."),
    )
}
