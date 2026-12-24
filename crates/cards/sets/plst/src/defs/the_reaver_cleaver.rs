use crate::helpers::*;
use crate::ids::THE_REAVER_CLEAVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Reaver Cleaver: Equipped creature gets +1/+1 and has trample and "Whenever this creature deals combat damage to a player or planeswalker, create that many Treasure tokens."
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(THE_REAVER_CLEAVER, "The Reaver Cleaver", "{2}{R}", "{3}")
        .legendary()
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    combat_damage_to_player_or_planeswalker(ObjectFilter::attached_self()),
                    vec![],
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("dmu", token_ids::TREASURE),
                        Amount::EventAmount,
                    ),
                )
                .with_text("Whenever this creature deals combat damage to a player or planeswalker, create that many Treasure tokens."),
            ),
        }))
}
