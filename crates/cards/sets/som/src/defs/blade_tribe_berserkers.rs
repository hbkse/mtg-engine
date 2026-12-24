use crate::helpers::*;
use crate::ids::BLADE_TRIBE_BERSERKERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Blade-Tribe Berserkers: Metalcraft — When this creature enters, if you control three or more artifacts, this creature gets +3/+3 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADE_TRIBE_BERSERKERS,
        "Blade-Tribe Berserkers",
        "{3}{R}",
        &["Human", "Berserker"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            metalcraft(),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(3),
                    toughness: Amount::Fixed(3),
                },
                Effect::gain_keyword(Objects::This, Keyword::Haste),
            ]),
        )
        .with_text("Metalcraft — When this creature enters, if you control three or more artifacts, this creature gets +3/+3 and gains haste until end of turn."),
    )
}
