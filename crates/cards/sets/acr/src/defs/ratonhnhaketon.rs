use crate::helpers::*;
use crate::ids::RATONHNHAKETON;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ratonhnhaké꞉ton: As long as Ratonhnhaké꞉ton hasn't dealt damage yet, it has hexproof and can't be blocked.
// Whenever Ratonhnhaké꞉ton deals combat damage to a player, create a 1/1 black Assassin creature token with menace. When you do, return target Equipment card from your graveyard to the battlefield, then attach it to that token.
pub fn card() -> CardDefinition {
    let has_dealt_none = || ObjectFilter::attached_self().dealt_damage(false);
    CardDefinition::creature(RATONHNHAKETON, "Ratonhnhaké꞉ton", "{W}{U}{B}", &["Human", "Assassin"], 3, 3)
        .legendary()
        // Rule 120.1: any damage it has dealt since it entered.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: has_dealt_none(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: has_dealt_none(),
            restriction: Restriction::CantBeBlocked,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("acr", token_ids::ASSASSIN_1_1_BLACK_MENACE), 1).named("created"),
                    // "When you do" (603.12): only if a token was created.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("created"),
                            n: 1,
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(
                                ObjectFilter::card_in_graveyard()
                                    .subtype("Equipment")
                                    .you_own(),
                            )],
                            effect: Box::new(Effect::seq(vec![
                                Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
                                Effect::Attach {
                                    what: Objects::named("entered"),
                                    to: Objects::named("created"),
                                },
                            ])),
                        },
                    ),
                ]),
            )
            .with_text("Whenever Ratonhnhaké꞉ton deals combat damage to a player, create a 1/1 black Assassin creature token with menace. When you do, return target Equipment card from your graveyard to the battlefield, then attach it to that token."),
        )
}
