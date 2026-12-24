use crate::helpers::*;
use crate::ids::KIRI_ONNA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Kiri-Onna: When this creature enters, return target creature to its owner's hand.
// Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KIRI_ONNA, "Kiri-Onna", "{4}{U}", &["Spirit"], 2, 2)
.with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target creature to its owner's hand."),
    )
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            }).with_text("Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand."))
}
