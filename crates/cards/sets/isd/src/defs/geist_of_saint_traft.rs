use crate::helpers::*;
use crate::ids::GEIST_OF_SAINT_TRAFT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;

// Geist of Saint Traft: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// Whenever Geist of Saint Traft attacks, create a 4/4 white Angel creature token with flying that's tapped and attacking. Exile that token at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GEIST_OF_SAINT_TRAFT, "Geist of Saint Traft", "{1}{W}{U}", &["Spirit", "Cleric"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::Hexproof])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("isd", token_ids::ANGEL_4_4_WHITE_FLYING), 1).tokens_tapped().named("created"),
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                    Effect::delayed(DelayedAt::EndOfCombat, Effect::exile(Objects::named("created"))),
                ]),
            )
            .with_text("Whenever Geist of Saint Traft attacks, create a 4/4 white Angel creature token with flying that's tapped and attacking. Exile that token at end of combat."),
        )
}
