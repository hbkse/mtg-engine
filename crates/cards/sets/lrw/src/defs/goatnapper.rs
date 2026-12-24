use crate::ids::GOATNAPPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goatnapper: When this creature enters, untap target Goat and gain control of it until end of turn. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOATNAPPER,
        "Goatnapper",
        "{2}{R}",
        &["Goblin", "Rogue"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // Rule 109.2: any Goat permanent (changelings are Goats).
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Goat"))],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("When this creature enters, untap target Goat and gain control of it until end of turn. It gains haste until end of turn."),
    )
}
