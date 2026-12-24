use crate::ids::THE_KINGPIN_OF_CRIME;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// The Kingpin of Crime: Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
// Whenever you attack, you may pay 2 life. If you do, until end of turn, creatures you control with toughness greater than their power assign combat damage equal to their toughness rather than their power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_KINGPIN_OF_CRIME,
        "The Kingpin of Crime",
        "{1}{W}{B}",
        &["Human", "Villain"],
        1,
        5,
    )
    .legendary()
    .with_ability(Ability::extort())
    .with_ability(
        // "Until end of turn, [a rule for those creatures]": a rule the
        // player has until the turn ends, which applies to creatures
        // that match later too (rule 611.2c).
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: ManaCost::default(),
                    life: 2,
                },
                then: Some(Box::new(Effect::grant_player_abilities(vec![Ability::Static(
                        StaticAbility::AssignCombatDamageByToughness {
                            filter: ObjectFilter::creature()
                                .you_control()
                                .toughness_above_power(),
                        },
                    )]))),
                otherwise: None,
            },
        )
        .with_text("Whenever you attack, you may pay 2 life. If you do, until end of turn, creatures you control with toughness greater than their power assign combat damage equal to their toughness rather than their power."),
    )
}
