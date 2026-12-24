use crate::ids::LEYLINE_OF_RESONANCE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Leyline of Resonance: If this card is in your opening hand, you may begin the game with it on the battlefield.
// Whenever you cast an instant or sorcery spell that targets only a single creature you control, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEYLINE_OF_RESONANCE, "Leyline of Resonance", "{2}{R}{R}")
        .with_ability(Ability::Static(StaticAbility::may_begin_game_on_battlefield()))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .any_type(&[CardType::Instant, CardType::Sorcery])
                        // Rule 115.9c.
                        .targets_only(ObjectFilter::creature().you_control()),
                ),
                vec![],
                Effect::copy_spell(Objects::Triggering),
            )
            .with_text("Whenever you cast an instant or sorcery spell that targets only a single creature you control, copy that spell. You may choose new targets for the copy."),
        )
}
