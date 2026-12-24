use crate::helpers::*;
use crate::ids::GRUB_STORIED_MATRIARCH_GRUB_NOTORIOUS_AUNTIE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Grub, Storied Matriarch: Menace
// Whenever this creature enters or transforms into Grub, Storied Matriarch, return up to one target Goblin card from your graveyard to your hand.
// At the beginning of your first main phase, you may pay {R}. If you do, transform Grub.
// // Grub, Notorious Auntie: Menace
// Whenever Grub attacks, you may blight 1. If you do, create a tapped and attacking token that's a copy of the blighted creature, except it has "At the beginning of the end step, sacrifice this token."
// At the beginning of your first main phase, you may pay {B}. If you do, transform Grub.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRUB_STORIED_MATRIARCH_GRUB_NOTORIOUS_AUNTIE,
        "Grub, Storied Matriarch",
        "{2}{B}",
        &["Goblin", "Warlock"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::transforms_into_this()]),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().subtype("Goblin"),
            )
            .optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever this creature enters or transforms into Grub, Storied Matriarch, return up to one target Goblin card from your graveyard to your hand."),
    )
    .with_ability(first_main_phase_transform(
        "{R}",
        "At the beginning of your first main phase, you may pay {R}. If you do, transform Grub.",
    ))
    .with_back_face(
        CardDefinition::creature(
            GRUB_STORIED_MATRIARCH_GRUB_NOTORIOUS_AUNTIE,
            "Grub, Notorious Auntie",
            "",
            &["Goblin", "Warrior"],
            2,
            1,
        )
        .legendary()
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                // Rule 701.68c: the blighted creature is the one chosen.
                Effect::may_blight(
                    1,
                    Effect::seq(vec![
                        // Rules 110.5b / 508.4: it enters tapped (it never
                        // "becomes tapped") and attacking (it never
                        // "attacked").
                        Effect::CreateTokenCopies {
                            attached_to: None,
                            of: Objects::named("blighted"),
                            count: Amount::Fixed(1),
                            extra: vec![Ability::triggered(
                                Trigger::step_begins(Step::End, Who::Any),
                                vec![],
                                Effect::sacrifice(Objects::This),
                            )
                            .with_text("At the beginning of the end step, sacrifice this token.")],
                            extra_subtypes: vec![],
                            player: None,
                            except: Default::default(),
                            tapped: true,
}.named("created"),
                        Effect::PutIntoCombatAttacking(Objects::named("created")),
                    ]),
                ),
            )
            .with_text("Whenever Grub attacks, you may blight 1. If you do, create a tapped and attacking token that's a copy of the blighted creature, except it has \"At the beginning of the end step, sacrifice this token.\""),
        )
        .with_ability(first_main_phase_transform(
            "{B}",
            "At the beginning of your first main phase, you may pay {B}. If you do, transform Grub.",
        )),
    )
}
