use crate::helpers::*;
use crate::ids::GRILKA_WIDOWED_WARRIOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Grilka, Widowed Warrior: When Grilka enters, gain control of target creature an opponent controls until end of turn. Untap it. Until end of turn, it gains trample, haste, and "Whenever this creature deals combat damage to a player, create that many tapped Treasure tokens."
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRILKA_WIDOWED_WARRIOR, "Grilka, Widowed Warrior", "{5}{R}", &["Klingon", "Warrior"], 5, 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                    Effect::gain_ability(
                        Objects::Target(0),
                        Ability::triggered(
                            Trigger::this_deals_combat_damage_to_player(),
                            vec![],
                            Effect::create_tokens_for(
                                PlayerRef::Controller,
                                token("trc", token_ids::TREASURE),
                                Amount::EventAmount,
                            )
                            .tokens_tapped(),
                        )
                        .with_text("Whenever this creature deals combat damage to a player, create that many tapped Treasure tokens."),
                    ),
                ]),
            )
            .with_text("When Grilka enters, gain control of target creature an opponent controls until end of turn. Untap it. Until end of turn, it gains trample, haste, and \"Whenever this creature deals combat damage to a player, create that many tapped Treasure tokens.\""),
        )
}
