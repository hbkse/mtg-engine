use crate::ids::REVOLUTIONIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Revolutionist: When this creature enters, return target instant or sorcery card from your graveyard to your hand.
// Madness {3}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REVOLUTIONIST,
        "Revolutionist",
        "{5}{R}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target instant or sorcery card from your graveyard to your hand."),
    )
    .with_ability(Ability::madness("{3}{R}"))
}
