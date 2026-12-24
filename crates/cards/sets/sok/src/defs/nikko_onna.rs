use crate::helpers::*;
use crate::ids::NIKKO_ONNA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Enchantment;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Nikko-Onna: When this creature enters, destroy target enchantment.
// Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIKKO_ONNA, "Nikko-Onna", "{2}{W}", &["Spirit"], 2, 2)
.with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target enchantment."),
    )
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            }).with_text("Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand."))
}
