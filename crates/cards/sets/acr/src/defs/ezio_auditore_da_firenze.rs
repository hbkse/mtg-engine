use crate::helpers::*;
use crate::ids::EZIO_AUDITORE_DA_FIRENZE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ezio Auditore da Firenze: Menace
// Assassin spells you cast have freerunning {B}{B}. (You may cast a spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
// Whenever Ezio deals combat damage to a player, you may pay {W}{U}{B}{R}{G} if that player has 10 or less life. When you do, that player loses the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EZIO_AUDITORE_DA_FIRENZE, "Ezio Auditore da Firenze", "{1}{B}", &["Human", "Assassin"], 3, 2)
        .legendary()
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell().subtype("Assassin"),
            ability: Box::new(Ability::freerunning("{B}{B}")),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                // The life total is checked only as this resolves, not when
                // the reflexive trigger (rule 603.12) does.
                Effect::when(
                    Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: Amount::LifeOf(PlayerRef::Triggering),
                        n: 11,
                    })),
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Mana {
                            mana: cost("{W}{U}{B}{R}{G}"),
                            life: 0,
                        },
                        then: Some(Box::new(Effect::ReflexiveTrigger {
                            targets: vec![],
                            effect: Box::new(Effect::LoseGame {
                                player: PlayerRef::Triggering,
                            }),
                        })),
                        otherwise: None,
                    },
                ),
            )
            .with_text("Whenever Ezio deals combat damage to a player, you may pay {W}{U}{B}{R}{G} if that player has 10 or less life. When you do, that player loses the game."),
        )
}
