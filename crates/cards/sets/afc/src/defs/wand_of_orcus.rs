use crate::helpers::*;
use crate::ids::WAND_OF_ORCUS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wand of Orcus: Whenever equipped creature attacks or blocks, it and Zombies you control gain deathtouch until end of turn.
// Whenever equipped creature deals combat damage to a player, create that many 2/2 black Zombie creature tokens.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WAND_OF_ORCUS, "Wand of Orcus", "{2}{B}", "{3}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::attacks(ObjectFilter::attached()),
                    Trigger::Blocks {
                        what: ObjectFilter::attached(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Triggering, Keyword::Deathtouch),
                    Effect::gain_keyword(
                        Objects::Matching(ObjectFilter::permanent().subtype("Zombie").you_control()),
                        Keyword::Deathtouch,
                    ),
                ]),
            )
            .with_text("Whenever equipped creature attacks or blocks, it and Zombies you control gain deathtouch until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("afc", token_ids::ZOMBIE_2_2_BLACK),
                    Amount::EventAmount,
                ),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, create that many 2/2 black Zombie creature tokens."),
        )
}
