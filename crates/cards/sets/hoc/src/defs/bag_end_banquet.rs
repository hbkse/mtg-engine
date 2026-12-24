use crate::helpers::*;
use crate::ids::BAG_END_BANQUET;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Bag End Banquet: When this artifact enters, create three Food tokens.
// {T}: Add {C} for each Food you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BAG_END_BANQUET, "Bag End Banquet", "{6}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("hob", token_ids::FOOD), 3))
                .with_text("When this artifact enters, create three Food tokens."),
        )
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Per {
            mana: ManaType::Colorless,
            filter: ObjectFilter::permanent().subtype("Food").you_control(),
        })))
}
