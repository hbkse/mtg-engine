use crate::helpers::*;
use crate::ids::WISHING_WELL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Wishing Well: {T}: Put a coin counter on this artifact. When you do, you may cast target instant or sorcery card with mana value equal to the number of coin counters on this artifact from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WISHING_WELL, "Wishing Well", "{3}{U}").with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("coin"),
                    count: Amount::Fixed(1),
                },
                // Rule 603.12: the reflexive trigger's amounts are bound as
                // it triggers.
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        instant_or_sorcery_in_your_graveyard().mana_value_amount(
                            Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(named("coin")),
                            },
                        ),
                    )],
                    effect: Box::new(Effect::CastIfAble {
less: 0,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: true,
                        cost: None,
                    }),
                },
            ]),
        )
        .with_text("{T}: Put a coin counter on this artifact. When you do, you may cast target instant or sorcery card with mana value equal to the number of coin counters on this artifact from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead. Activate only as a sorcery."),
    )
}
