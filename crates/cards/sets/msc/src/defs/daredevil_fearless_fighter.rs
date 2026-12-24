use crate::ids::DAREDEVIL_FEARLESS_FIGHTER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayUntil, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Daredevil, Fearless Fighter: Whenever a source you control deals damage to you, Daredevil deals that much damage to target opponent.
// Whenever Daredevil attacks, exile the top card of your library. Daredevil deals damage to you equal to that card's mana value. You may play it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAREDEVIL_FEARLESS_FIGHTER, "Daredevil, Fearless Fighter", "{2}{R}", &["Human", "Hero"], 3, 3)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::in_zone(FilterZone::Any).you_control(),
                None,
                DamageRecipient::Player(Who::You),
            ),
            vec![TargetSpec::opponent()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever a source you control deals damage to you, Daredevil deals that much damage to target opponent."),
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            })
            .named("exiled"),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Quantity {
                    of: Objects::named("exiled"),
                    what: Quantity::ManaValue,
                },
            },
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: false,
                terms: Default::default(),
            },
        ]))
        .with_text("Whenever Daredevil attacks, exile the top card of your library. Daredevil deals damage to you equal to that card's mana value. You may play it this turn."),
    )
}
