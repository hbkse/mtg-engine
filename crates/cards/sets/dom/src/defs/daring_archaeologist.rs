use crate::helpers::*;
use crate::ids::DARING_ARCHAEOLOGIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Daring Archaeologist: When this creature enters, you may return target artifact card from your graveyard to your hand.
// Whenever you cast a historic spell, put a +1/+1 counter on this creature. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARING_ARCHAEOLOGIST,
        "Daring Archaeologist",
        "{3}{W}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .you_own(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return target artifact card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::triggered(
            historic_spell_cast(),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you cast a historic spell, put a +1/+1 counter on this creature."),
    )
}
