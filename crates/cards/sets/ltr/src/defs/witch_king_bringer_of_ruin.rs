use crate::helpers::*;
use crate::ids::WITCH_KING_BRINGER_OF_RUIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Witch-king, Bringer of Ruin: Flying
// Whenever Witch-king attacks, defending player sacrifices a creature with the least power among creatures they control.
pub fn card() -> CardDefinition {
    // Rule 506.2: the defending player is the opponent.
    let theirs = || ObjectFilter::creature().opponent_controls();
    CardDefinition::creature(WITCH_KING_BRINGER_OF_RUIN, "Witch-king, Bringer of Ruin", "{4}{B}{B}", &["Wraith", "Noble"], 5, 3)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_attacks(Effect::PlayerSacrifices {
                player: PlayerRef::DefendingPlayer,
                filter: ObjectFilter::creature().max_power_amount(Amount::Aggregate {
                    over: Objects::Matching(theirs()),
                    what: Aggregate::LeastPower,
                }),
                count: Amount::Fixed(1),
            })
            .with_text("Whenever Witch-king attacks, defending player sacrifices a creature with the least power among creatures they control."),
        )
}
