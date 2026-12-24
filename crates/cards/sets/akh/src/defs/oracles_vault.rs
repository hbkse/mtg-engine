use crate::helpers::*;
use crate::ids::ORACLES_VAULT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Oracle's Vault: {2}, {T}: Exile the top card of your library. Until end of turn, you may play that card. Put a brick counter on this artifact.
// {T}: Exile the top card of your library. Until end of turn, you may play that card without paying its mana cost. Activate only if there are three or more brick counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ORACLES_VAULT, "Oracle's Vault", "{4}")
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
                put_counters(Objects::This, named("brick"), 1),
            ]),
        )
        .with_text("{2}, {T}: Exile the top card of your library. Until end of turn, you may play that card. Put a brick counter on this artifact."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast { amount: Amount::Quantity { of: Objects::This, what: Quantity::Counters(named("brick")) }, n: 3 }),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    }).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: true,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ]),
            )
        })
        .with_text("{T}: Exile the top card of your library. Until end of turn, you may play that card without paying its mana cost. Activate only if there are three or more brick counters on this artifact."),
    )
}
