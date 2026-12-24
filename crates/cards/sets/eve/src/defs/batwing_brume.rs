use crate::helpers::*;
use crate::ids::BATWING_BRUME;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Batwing Brume: Prevent all combat damage that would be dealt this turn if {W} was spent to cast this spell. Each player loses 1 life for each attacking creature they control if {B} was spent to cast this spell. (Do both if {W}{B} was spent.)
pub fn card() -> CardDefinition {
    // Rule 601.2h, judged as it resolves (a copy never had mana spent).
    let spent = |kind: ManaType| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaOfTypeSpentToCast(kind),
        },
        n: 1,
    };
    CardDefinition::instant(BATWING_BRUME, "Batwing Brume", "{1}{W/B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::when(
                spent(ManaType::White),
                // Rules 615.1a, 611.2c: a prevention effect for the rest of the turn.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                    combat: Some(true),
                    to: None,
                    to_player: None,
                    from: None,
                    amount: Default::default(),
                    then: None,
                })]),
            ),
            Effect::when(
                spent(ManaType::Black),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::LoseLife {
                        player: PlayerRef::ThatPlayer,
                        amount: count(
                            ObjectFilter::creature()
                                .attacking()
                                .controlled_by_that_player(),
                        ),
                    }),
                },
            ),
        ]),
    )
}
