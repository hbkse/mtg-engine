use crate::ids::RESILIENT_KHENRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// When this creature enters, you may have target creature get +X/+X until end of turn, where X is this creature's power.
// Eternalize {4}{G}{G} ({4}{G}{G}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Jackal Wizard with no mana cost. Eternalize only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESILIENT_KHENRA,
        "Resilient Khenra",
        "{1}{G}",
        &["Jackal", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
                    toughness: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
                }),
            },
        )
        .with_text("When this creature enters, you may have target creature get +X/+X until end of turn, where X is this creature's power."),
    )
    .with_ability(Ability::eternalize("{4}{G}{G}"))
}
