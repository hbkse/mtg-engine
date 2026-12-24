use crate::helpers::*;
use crate::ids::HUSTLE_BUSTLE;
use mtg_engine_core::ability::{Keyword::Trample, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hustle // Bustle
// Hustle ({U/R}, Instant): Target creature attacks or blocks this turn if able.
// Bustle ({4}{R/G}{R/G}, Sorcery): Creatures you control get +2/+2 and gain trample until end of turn. You may turn a creature you control face up.
pub fn card() -> CardDefinition {
    let id = HUSTLE_BUSTLE;
    // Rules 508.1d / 509.1c: a requirement for each declaration this turn;
    // the creature can only ever be able to do one of them.
    let this_turn = |restriction| Effect::restrict(Objects::Target(0), restriction);
    // Rules 709.1 / 709.3b: a split card, each half with its own type line.
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Hustle", "{U/R}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                this_turn(Restriction::attacks_this_turn_if_able()),
                this_turn(Restriction::BlocksIfAble),
            ]),
        ),
        CardDefinition::sorcery(id, "Bustle", "{4}{R/G}{R/G}").spell(
            vec![],
            Effect::seq(vec![
                pump_team(2, 2),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
                // Rule 708.8: turned face up by an effect, with no cost.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::creature().you_control().face_down(true),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::TurnFaceUp(Objects::named("chosen")),
            ]),
        ),
    )
}
