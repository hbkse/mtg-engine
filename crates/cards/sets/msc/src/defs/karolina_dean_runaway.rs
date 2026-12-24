use crate::ids::KAROLINA_DEAN_RUNAWAY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Karolina Dean, Runaway: Flying
// At the beginning of your first main phase, add {W}{U}{B}{R}{G}. This mana can't be spent to cast spells from your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAROLINA_DEAN_RUNAWAY, "Karolina Dean, Runaway", "{3}{R}", &["Alien", "Hero"], 3, 3)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 505.1a: the first main phase is the precombat one.
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![
                    ManaType::White,
                    ManaType::Blue,
                    ManaType::Black,
                    ManaType::Red,
                    ManaType::Green,
                ]),
                // Rule 106.6: anything but a spell cast from your hand.
                restriction: Some(ManaRestriction {
                    other_costs: true,
                    // Judged by the zone it's cast from (601.2a); an
                    // opponent's hand isn't yours.
                    spells: Some(ObjectFilter::spell().not_cast_from_hand()),
                    abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        )
        .with_text("At the beginning of your first main phase, add {W}{U}{B}{R}{G}. This mana can't be spent to cast spells from your hand."),
    )
}
