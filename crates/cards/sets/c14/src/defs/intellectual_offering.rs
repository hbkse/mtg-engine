use crate::helpers::*;
use crate::ids::INTELLECTUAL_OFFERING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Intellectual Offering: Choose an opponent. You and that player each draw three cards.
// Choose an opponent. Untap all nonland permanents you control and all nonland permanents that player controls.
pub fn card() -> CardDefinition {
    // Two players: each "choose an opponent" has one to choose.
    CardDefinition::instant(INTELLECTUAL_OFFERING, "Intellectual Offering", "{4}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::ThatPlayer,
                    count: Amount::Fixed(3),
                }),
            },
            Effect::Untap(Objects::Matching(nonland_permanent())),
        ]),
    )
}
