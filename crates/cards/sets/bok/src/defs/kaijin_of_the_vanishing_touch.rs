use crate::ids::KAIJIN_OF_THE_VANISHING_TOUCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Kaijin of the Vanishing Touch: Defender (This creature can't attack.)
// Whenever this creature blocks a creature, return that creature to its owner's hand at end of combat. (Return it only if it's on the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAIJIN_OF_THE_VANISHING_TOUCH, "Kaijin of the Vanishing Touch", "{1}{U}", &["Spirit"], 0, 3)
.with_keywords(&[Keyword::Defender])
.with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: None,
            },
            vec![],
            Effect::delayed(DelayedAt::EndOfCombat, Effect::ReturnToHand(Objects::Triggering)),
        )
        .with_text("Whenever this creature blocks a creature, return that creature to its owner's hand at end of combat. (Return it only if it's on the battlefield.)"),
    )
}
