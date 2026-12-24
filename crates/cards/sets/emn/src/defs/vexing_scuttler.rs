use crate::helpers::*;
use crate::ids::VEXING_SCUTTLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::TargetSpec;

// Vexing Scuttler: Emerge {6}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// When you cast this spell, you may return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VEXING_SCUTTLER, "Vexing Scuttler", "{8}", &["Eldrazi", "Crab"], 4, 5)
    .with_ability(Ability::emerge("{6}{U}"))
    .with_ability(
        Ability::triggered(Trigger::you_cast_this_spell(), vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())], Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            })
            .with_text("When you cast this spell, you may return target instant or sorcery card from your graveyard to your hand."),
    )
}
