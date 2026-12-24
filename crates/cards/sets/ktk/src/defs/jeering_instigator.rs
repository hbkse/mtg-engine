use crate::ids::JEERING_INSTIGATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Jeering Instigator: Morph {2}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, if it's your turn, gain control of another target creature until end of turn. Untap that creature. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JEERING_INSTIGATOR, "Jeering Instigator", "{1}{R}", &["Goblin", "Rogue"], 2, 1)
    .with_ability(Ability::morph("{2}{R}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::turned_face_up(),
            Condition::YourTurn,
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("When this creature is turned face up, if it's your turn, gain control of another target creature until end of turn. Untap that creature. It gains haste until end of turn."),
    )
}
