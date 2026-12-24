use crate::ids::ALANIA_DIVERGENT_STORM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Alania, Divergent Storm: Whenever you cast a spell, if it's the first instant spell, the first sorcery spell, or the first Otter spell other than Alania you've cast this turn, you may have target opponent draw a card. If you do, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    // Rule 601.2i: one spell filter, each alternative counting only its own
    // kind of spell ("other than Alania": not the spell Alania was, 201.5),
    // so a spell that's the first of two kinds triggers it once.
    let first = |among: ObjectFilter| ObjectFilter::spell().nth_among_spells_this_turn(1, among);
    let first_of_a_kind = ObjectFilter::spell().any_of(vec![
        first(ObjectFilter::spell().any_type(&[CardType::Instant])),
        first(ObjectFilter::spell().any_type(&[CardType::Sorcery])),
        first(ObjectFilter::spell().subtype("Otter").other()),
    ]);
    CardDefinition::creature(
        ALANIA_DIVERGENT_STORM,
        "Alania, Divergent Storm",
        "{3}{U}{R}",
        &["Otter", "Wizard"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        // Rule 603.4: the intervening "if" is checked again as it resolves.
        Ability::triggered_if(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            Condition::Matches {
                what: Objects::Triggering,
                filter: first_of_a_kind,
            },
            vec![TargetSpec::opponent()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(1),
                    },
                    // Rule 707.10c: the copy may have new targets.
                    Effect::copy_spell(Objects::Triggering),
                ])),
            },
        )
        .with_text("Whenever you cast a spell, if it's the first instant spell, the first sorcery spell, or the first Otter spell other than Alania you've cast this turn, you may have target opponent draw a card. If you do, copy that spell. You may choose new targets for the copy."),
    )
}
