use crate::helpers::*;
use crate::ids::ARCANE_ENDEAVOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Arcane Endeavor: Roll two d8 and choose one result. Draw cards equal to that result. Then you may cast an instant or sorcery spell with mana value less than or equal to the other result from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARCANE_ENDEAVOR, "Arcane Endeavor", "{5}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::roll_and_choose(2, 8, "that result", "the other result"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("that result"),
            },
            Effect::may_cast(
                Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                true,
            )
            .casting_spells(instant_or_sorcery_spell())
            .cast_mana_value_at_most(Amount::named("the other result")),
        ]),
    )
}
