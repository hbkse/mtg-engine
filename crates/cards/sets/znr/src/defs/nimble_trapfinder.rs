use crate::helpers::*;
use crate::ids::NIMBLE_TRAPFINDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Nimble Trapfinder: This creature can't be blocked if you had another Cleric, Rogue, Warrior, or Wizard enter the battlefield under your control this turn.
// At the beginning of combat on your turn, if you have a full party, creatures you control gain "Whenever this creature deals combat damage to a player, draw a card" until end of turn.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::permanent().you_control().other();
    let party_type = any().any_of(vec![
        any().subtype("Cleric"),
        any().subtype("Rogue"),
        any().subtype("Warrior"),
        any().subtype("Wizard"),
    ]);
    CardDefinition::creature(NIMBLE_TRAPFINDER, "Nimble Trapfinder", "{1}{U}", &["Human", "Rogue"], 2, 1)
        .with_ability(Ability::as_long_as(
            Condition::happened_this_turn(EventFilter::enters(party_type)),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBeBlocked,
            },
        ))
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                full_party(),
                vec![],
                Effect::gain_ability(
                    Objects::Matching(creatures_you_control()),
                    Ability::triggered(
                        Trigger::this_deals_combat_damage_to_player(),
                        vec![],
                        Effect::draw(1),
                    )
                    .with_text("Whenever this creature deals combat damage to a player, draw a card"),
                ),
            )
            .with_text("At the beginning of combat on your turn, if you have a full party, creatures you control gain \"Whenever this creature deals combat damage to a player, draw a card\" until end of turn."),
        )
}
