use crate::ids::SOUL_SEIZER_GHASTLY_HAUNTING;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Soul Seizer: Flying
// When this creature deals combat damage to a player, you may transform it. If you do, attach it to target creature that player controls.
// // Ghastly Haunting: Enchant creature
// You control enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOUL_SEIZER_GHASTLY_HAUNTING, "Soul Seizer", "{3}{U}{U}", &["Spirit"], 1, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::TriggeringPlayer),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Transform(Objects::This),
                        Effect::Attach {
                            what: Objects::This,
                            to: Objects::Target(0),
                        },
                    ])),
                },
            )
            .with_text("When this creature deals combat damage to a player, you may transform it. If you do, attach it to target creature that player controls."),
        )
        .with_back_face(
            CardDefinition::aura(SOUL_SEIZER_GHASTLY_HAUNTING, "Ghastly Haunting", "", ObjectFilter::creature())
                .with_color_indicator(&[Color::Blue])
                .with_ability(Ability::Static(StaticAbility::GainControlOfAttached)),
        )
}
