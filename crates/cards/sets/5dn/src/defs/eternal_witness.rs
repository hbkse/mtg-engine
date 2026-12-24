use crate::ids::ETERNAL_WITNESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Eternal Witness: When this creature enters, you may return target card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let in_graveyard = || TargetSpec::object(ObjectFilter::card_in_graveyard().you_own());
    CardDefinition::creature(ETERNAL_WITNESS, "Eternal Witness", "{1}{G}{G}", &["Human", "Shaman"], 2, 1)
.with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![in_graveyard()],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return target card from your graveyard to your hand."),
    )
}
