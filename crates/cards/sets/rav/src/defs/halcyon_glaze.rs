use crate::ids::HALCYON_GLAZE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Halcyon Glaze: Whenever you cast a creature spell, this enchantment becomes a 4/4 Illusion creature with flying in addition to its other types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HALCYON_GLAZE, "Halcyon Glaze", "{1}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Illusion".into()],
                    set_base_pt: Some((4, 4)),
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                }),
            ),
        )
        .with_text("Whenever you cast a creature spell, this enchantment becomes a 4/4 Illusion creature with flying in addition to its other types until end of turn."),
    )
}
