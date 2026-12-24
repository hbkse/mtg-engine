use crate::helpers::*;
use crate::ids::ABSORBING_MAN;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Absorbing Man: Vigilance
// At the beginning of your first main phase, until your next turn, Absorbing Man becomes a copy of up to one target artifact, non-Aura enchantment, or land, except his name is Absorbing Man, he's a legendary 4/4 Human Villain creature in addition to his other types, and he has vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABSORBING_MAN,
        "Absorbing Man",
        "{1}{G}{U}",
        &["Human", "Villain"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Artifact, CardType::Enchantment, CardType::Land])
                    .not_subtype("Aura"),
            )
            .optional()],
            // Rules 707.9b-c: the exceptions are part of the copy effect.
            Effect::UntilYourNextTurn(Box::new(Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::Target(0),
                except: CopyExceptions {
                    name: Some("Absorbing Man".into()),
                    power_toughness: Some((4, 4)),
                    add_types: vec![CardType::Creature],
                    add_subtypes: strings(&["Human", "Villain"]),
                    add_supertypes: vec![Supertype::Legendary],
                    add_abilities: vec![Ability::Keyword(Keyword::Vigilance)],
                    ..Default::default()
                },
                keep_this_ability: false,
                until_end_of_turn: true,
            })),
        )
        .with_text("At the beginning of your first main phase, until your next turn, Absorbing Man becomes a copy of up to one target artifact, non-Aura enchantment, or land, except his name is Absorbing Man, he's a legendary 4/4 Human Villain creature in addition to his other types, and he has vigilance."),
    )
}
