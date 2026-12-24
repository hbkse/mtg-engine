use crate::ids::EVANGELIZE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Evangelize: Buyback {2}{W}{W} (You may pay an additional {2}{W}{W} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Gain control of target creature of an opponent's choice they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EVANGELIZE, "Evangelize", "{4}{W}")
        .with_ability(Ability::buyback("{2}{W}{W}"))
        .spell(
            // Rule 601.2c: the opponent chooses the target as it's cast.
            vec![
                TargetSpec::object(ObjectFilter::creature().opponent_controls())
                    .of_an_opponents_choice(),
            ],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
}
