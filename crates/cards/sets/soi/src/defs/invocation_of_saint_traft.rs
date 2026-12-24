use crate::helpers::*;
use crate::ids::INVOCATION_OF_SAINT_TRAFT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Invocation of Saint Traft: Enchant creature
// Enchanted creature has "Whenever this creature attacks, create a 4/4 white Angel creature token with flying that's tapped and attacking. Exile that token at end of combat."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INVOCATION_OF_SAINT_TRAFT,
        "Invocation of Saint Traft",
        "{1}{W}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::when_attacks(Effect::seq(vec![
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("soi", token_ids::ANGEL_4_4_WHITE_FLYING)),
                    count: 1.into(),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                }.named("created"),
                // Rule 508.4: it enters attacking.
                Effect::PutIntoCombatAttacking(Objects::named("created")),
                // Rule 603.7c: the token, fixed as the delayed trigger is created.
                Effect::Delayed {
                    at: DelayedAt::EndOfCombat,
                    effect: Box::new(Effect::exile(Objects::named("created"))),
                    targets: vec![],
                    this_turn: false,
                },
            ]))
            .with_text("Whenever this creature attacks, create a 4/4 white Angel creature token with flying that's tapped and attacking. Exile that token at end of combat."),
        ),
    }))
}
