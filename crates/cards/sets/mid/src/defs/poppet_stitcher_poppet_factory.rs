use crate::helpers::*;
use crate::ids::POPPET_STITCHER_POPPET_FACTORY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Poppet Stitcher: Whenever you cast an instant or sorcery spell, create a 2/2 black Zombie creature token with decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
// At the beginning of your upkeep, if you control three or more creature tokens, you may transform this creature.
// // Poppet Factory: Creature tokens you control lose all abilities and have base power and toughness 3/3.
// At the beginning of your upkeep, you may transform this artifact.
pub fn card() -> CardDefinition {
    let tokens = || ObjectFilter::creature().token(true).you_control();
    CardDefinition::creature(
        POPPET_STITCHER_POPPET_FACTORY,
        "Poppet Stitcher",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, instant_or_sorcery_spell()),
            vec![],
            Effect::create_tokens(token("mid", token_ids::ZOMBIE_2_2_BLACK_DECAYED), 1),
        )
        .with_text("Whenever you cast an instant or sorcery spell, create a 2/2 black Zombie creature token with decayed."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            control_at_least(tokens(), 3),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Transform(Objects::This)),
            },
        )
        .with_text("At the beginning of your upkeep, if you control three or more creature tokens, you may transform this creature."),
    )
    .with_back_face(
        CardDefinition::artifact(POPPET_STITCHER_POPPET_FACTORY, "Poppet Factory", "")
            .with_color_indicator(&[Color::Blue])
            .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
                filter: tokens(),
                changes: CharacteristicChanges {
                    lose_all_abilities: true,
                    set_base_pt: Some((3, 3)),
                    ..Default::default()
                },
            }))
            .with_ability(
                Ability::triggered(
                    Trigger::your_upkeep(),
                    vec![],
                    Effect::Optional {
                        effect: Box::new(Effect::Transform(Objects::This)),
                    },
                )
                .with_text("At the beginning of your upkeep, you may transform this artifact."),
            ),
    )
}
