use crate::helpers::*;
use crate::ids::FORBIDDEN_ORCHARD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Forbidden Orchard: {T}: Add one mana of any color.
// Whenever you tap this land for mana, target opponent creates a 1/1 colorless Spirit creature token.
pub fn card() -> CardDefinition {
    let any_color = || {
        mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        )
    };
    CardDefinition::land(FORBIDDEN_ORCHARD, "Forbidden Orchard")
.with_ability(any_color())
.with_ability(Ability::triggered(Trigger::TappedForMana(ObjectFilter::attached_self()), vec![TargetSpec::opponent()], Effect::create_tokens_for(PlayerRef::Target(0), token("chk", token_ids::SPIRIT_1_1_COLORLESS), Amount::Fixed(1))).with_text("Whenever you tap this land for mana, target opponent creates a 1/1 colorless Spirit creature token."))
}
