use crate::helpers::*;
use crate::ids::SATYA_AETHERFLUX_GENIUS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Satya, Aetherflux Genius: Menace, haste
// Whenever Satya attacks, create a tapped and attacking token that's a copy of up to one other target nontoken creature you control. You get {E}{E} (two energy counters). At the beginning of the next end step, sacrifice that token unless you pay an amount of {E} equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SATYA_AETHERFLUX_GENIUS,
        "Satya, Aetherflux Genius",
        "{1}{U}{R}{W}",
        &["Human", "Artificer"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creatures_you_control().other().token(false)).optional()],
            Effect::seq(vec![
                Effect::CreateTokenCopies {
                    of: Objects::Target(0),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: true,
 attached_to: None,
}
                .named("created"),
                // Rule 508.4: it enters attacking whatever you choose.
                Effect::PutIntoCombatAttacking(Objects::named("created")),
                Effect::energy(PlayerRef::Controller, 2),
                // Its mana value as you pay (608.2h). If more than one was
                // created, each is a token to pay for.
                at_next_end_step(Effect::ForEachObject {
                    what: Objects::named("created"),
                    effect: Box::new(Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Energy {
                            amount: Amount::Quantity {
                                of: Objects::Affected,
                                what: Quantity::ManaValue,
                            },
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::sacrifice(Objects::Affected))),
                    }),
                }),
            ]),
        )
        .with_text("Whenever Satya attacks, create a tapped and attacking token that's a copy of up to one other target nontoken creature you control. You get {E}{E} (two energy counters). At the beginning of the next end step, sacrifice that token unless you pay an amount of {E} equal to its mana value."),
    )
}
