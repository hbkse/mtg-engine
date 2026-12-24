use crate::helpers::*;
use crate::ids::CADAVER_IMP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cadaver Imp: Flying
// When this creature enters, you may return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CADAVER_IMP, "Cadaver Imp", "{1}{B}{B}", &["Imp"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            )
            .with_text("When this creature enters, you may return target creature card from your graveyard to your hand."),
        )
}
