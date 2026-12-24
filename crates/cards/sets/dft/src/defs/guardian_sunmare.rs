use crate::ids::GUARDIAN_SUNMARE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Guardian Sunmare: Ward {2}
// Whenever this creature attacks while saddled, search your library for a nonland permanent card with mana value 3 or less, put it onto the battlefield, then shuffle.
// Saddle 4
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_SUNMARE,
        "Guardian Sunmare",
        "{3}{W}{W}",
        &["Horse", "Mount"],
        5,
        5,
    )
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library()
                    .any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Planeswalker,
                        CardType::Battle,
                    ])
                    // Dryad Arbor is a creature but a land, not a nonland card.
                    .not_type(CardType::Land)
                    .max_mana_value(3),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Battlefield,
            },
        )
        .with_text("Whenever this creature attacks while saddled, search your library for a nonland permanent card with mana value 3 or less, put it onto the battlefield, then shuffle."),
    )
    .with_ability(Ability::saddle(4))
}
