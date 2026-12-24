use crate::helpers::*;
use crate::ids::DRACOPLASM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dracoplasm: Flying
// As this creature enters, sacrifice any number of creatures. This creature's power becomes the total power of those creatures and its toughness becomes their total toughness.
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRACOPLASM, "Dracoplasm", "{U}{R}", &["Shapeshifter"], 0, 0)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::AsEntersSacrifice {
            filter: ObjectFilter::creature(),
            counters_each: 0,
            becomes_their_total: true,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
        )
}
