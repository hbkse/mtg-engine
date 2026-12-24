use crate::helpers::*;
use crate::ids::KARI_ZEVS_EXPERTISE;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kari Zev's Expertise: Gain control of target creature or Vehicle until end of turn. Untap it. It gains haste until end of turn.
// You may cast a spell with mana value 2 or less from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KARI_ZEVS_EXPERTISE, "Kari Zev's Expertise", "{1}{R}{R}").spell(
        vec![TargetSpec::object(creature_or_vehicle())],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Haste),
            Effect::may_cast(
                Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                true,
            )
            .cast_mana_value_at_most(Amount::Fixed(2)),
        ]),
    )
}
