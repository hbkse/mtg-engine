use crate::helpers::*;
use crate::ids::YUKI_ONNA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Yuki-Onna: When this creature enters, destroy target artifact.
// Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(YUKI_ONNA, "Yuki-Onna", "{3}{R}", &["Spirit"], 3, 1)
.with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target artifact."),
    )
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            }).with_text("Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand."))
}
