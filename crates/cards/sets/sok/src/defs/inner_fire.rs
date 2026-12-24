use crate::ids::INNER_FIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Inner Fire: Add {R} for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INNER_FIRE, "Inner Fire", "{3}{R}").spell(
        vec![],
        Effect::produce(ManaProduce::Per {
            mana: ManaType::Red,
            filter: ObjectFilter::card_in_hand().you_own(),
        }),
    )
}
