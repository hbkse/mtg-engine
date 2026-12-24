use crate::helpers::*;
use crate::ids::PRIME_SPEAKER_VANNIFAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Prime Speaker Vannifar: {T}, Sacrifice another creature: Search your library for a creature card with mana value equal to 1 plus the sacrificed creature's mana value, put that card onto the battlefield, then shuffle. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let one_more = || {
        Box::new(Amount::Plus(
            Box::new(Amount::Quantity {
                of: Objects::PaidForCost,
                what: Quantity::ManaValue,
            }),
            1,
        ))
    };
    CardDefinition::creature(
        PRIME_SPEAKER_VANNIFAR,
        "Prime Speaker Vannifar",
        "{2}{G}{U}",
        &["Elf", "Ooze", "Wizard"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap, Cost::SacrificeMatching(creatures_you_control().other())],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .with(Predicate::ManaValueAmount {
                            min: Some(one_more()),
                            max: Some(one_more()),
                        }),
                    1,
                    CardDestination::Battlefield,
                ),
            )
        })
        .with_text("{T}, Sacrifice another creature: Search your library for a creature card with mana value equal to 1 plus the sacrificed creature's mana value, put that card onto the battlefield, then shuffle. Activate only as a sorcery."),
    )
}
