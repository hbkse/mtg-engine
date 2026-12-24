use crate::ids::DAWNS_REFLECTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::ObjectFilter;

// Dawn's Reflection: Enchant land
// Whenever enchanted land is tapped for mana, its controller adds an additional two mana in any combination of colors.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DAWNS_REFLECTION, "Dawn's Reflection", "{3}{G}", ObjectFilter::permanent().with_type(CardType::Land))
.with_ability(
        Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::attached()),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOf(That::Triggering),
                effect: Box::new(Effect::produce(ManaProduce::any_combination(
                    Amount::Fixed(2),
                ))),
            },
        )
        .with_text("Whenever enchanted land is tapped for mana, its controller adds an additional two mana in any combination of colors."),
    )
}
