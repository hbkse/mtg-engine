use crate::helpers::*;
use crate::ids::RIDDLEFORM;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Riddleform: Whenever you cast a noncreature spell, you may have this enchantment become a 3/3 Sphinx creature with flying in addition to its other types until end of turn.
// {2}{U}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RIDDLEFORM, "Riddleform", "{1}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(noncreature_spell()),
                vec![],
                Effect::Optional {
                    // Rule 205.1b: in addition to its other types.
                    effect: Box::new(Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![Creature],
                            add_subtypes: vec!["Sphinx".into()],
                            add_abilities: vec![Ability::Keyword(Flying)],
                            set_base_pt: Some((3, 3)),
                            ..Default::default()
                        }),
                    )),
                },
            )
            .with_text("Whenever you cast a noncreature spell, you may have this enchantment become a 3/3 Sphinx creature with flying in addition to its other types until end of turn."),
        )
        .with_ability(
            Ability::activated(vec![mana("{2}{U}")], vec![], Effect::scry(1))
                .with_text("{2}{U}: Scry 1."),
        )
}
