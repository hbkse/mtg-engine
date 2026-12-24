use crate::ids::POSSESSED_SKAAB;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Possessed Skaab: When this creature enters, return target instant, sorcery, or creature card from your graveyard to your hand.
// If this creature would die, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POSSESSED_SKAAB,
        "Possessed Skaab",
        "{3}{U}{B}",
        &["Zombie"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_control().any_type(&[
                    CardType::Instant,
                    CardType::Sorcery,
                    CardType::Creature,
                ]),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target instant, sorcery, or creature card from your graveyard to your hand."),
    )
    // Rule 614.1a: from the battlefield, where this ability works.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::Exile,
    }))
}
