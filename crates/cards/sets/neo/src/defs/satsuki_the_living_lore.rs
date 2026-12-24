use crate::ids::SATSUKI_THE_LIVING_LORE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Satsuki, the Living Lore: {T}: Put a lore counter on each Saga you control. Activate only as a sorcery.
// When Satsuki dies, choose up to one —
// • Return target Saga or enchantment creature you control to its owner's hand.
// • Return target Saga card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SATSUKI_THE_LIVING_LORE,
        "Satsuki, the Living Lore",
        "{G}{W}",
        &["Human", "Druid"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(ObjectFilter::permanent().subtype("Saga").you_control()),
                    counter: CounterKind::lore(),
                    count: Amount::Fixed(1),
                },
            )
        })
        .with_text("{T}: Put a lore counter on each Saga you control. Activate only as a sorcery."),
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_dies(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().you_control().any_of(vec![
                            ObjectFilter::permanent().subtype("Saga"),
                            ObjectFilter::creature()
                                .with(Predicate::Type(vec![CardType::Enchantment])),
                        ]),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard().subtype("Saga").you_control(),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
            false,
        )
        .choosing_up_to()
        .with_text("When Satsuki dies, choose up to one —\n• Return target Saga or enchantment creature you control to its owner's hand.\n• Return target Saga card from your graveyard to your hand."),
    )
}
