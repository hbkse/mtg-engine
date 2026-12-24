use crate::ids::WILDWOOD_ESCORT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wildwood Escort: When this creature enters, return target creature or battle card from your graveyard to your hand.
// If this creature would die, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDWOOD_ESCORT,
        "Wildwood Escort",
        "{4}{G}",
        &["Elf", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Creature, CardType::Battle])
                    .you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target creature or battle card from your graveyard to your hand."),
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::Exile,
    }))
}
