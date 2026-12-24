use crate::helpers::*;
use crate::ids::PATH_OF_THE_ENIGMA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::TargetSpec;

// Path of the Enigma: Target player draws four cards.
// Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If planeswalk gets more votes, planeswalk. If chaos gets more votes or the vote is tied, chaos ensues.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PATH_OF_THE_ENIGMA, "Path of the Enigma", "{4}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            },
            will_of_the_planeswalkers(),
        ]),
    )
}
