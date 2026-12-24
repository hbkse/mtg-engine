use crate::ids::FARRELS_MANTLE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, SourceRelation, TargetSpec};

// Farrel's Mantle: Enchant creature
// Whenever enchanted creature attacks and isn't blocked, its controller may have it deal damage equal to its power plus 2 to another target creature. If that player does, the attacking creature assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FARRELS_MANTLE,
        "Farrel's Mantle",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached()),
            vec![TargetSpec::object(ObjectFilter::creature().with(
                !Predicate::Source(SourceRelation::EnchantedOrEquipped),
            ))],
            Effect::ChosenBy {
                chooser: PlayerRef::ControllerOfAttached,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DealDamage {
                            from: Objects::Triggering,
                            to: DamageTo::Target(0),
                            amount: Amount::Plus(
                                Box::new(Amount::Quantity {
                                    of: Objects::Triggering,
                                    what: Quantity::Power,
                                }),
                                2,
                            ),
                        },
                        Effect::restrict(Objects::Triggering, Restriction::AssignsNoCombatDamage),
                    ])),
                }),
            },
        )
        .with_text("Whenever enchanted creature attacks and isn't blocked, its controller may have it deal damage equal to its power plus 2 to another target creature. If that player does, the attacking creature assigns no combat damage this turn."),
    )
}
