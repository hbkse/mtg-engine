use crate::helpers::*;
use crate::ids::JOCASTA_AUTOMATON_AVENGER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Jocasta, Automaton Avenger: Flying
// Whenever your commander deals combat damage to a player, put a +1/+1 counter on Jocasta.
// Whenever you attack with your commander, if this card is in your graveyard, you may return it to the battlefield tapped and attacking.
pub fn card() -> CardDefinition {
    // Rule 903.3: "your commander" is the commander of your deck, whoever
    // controls it; outside a Commander game there is none.
    let your_commander = || {
        ObjectFilter::permanent()
            .commander()
            .owned_by(ControllerFilter::You)
    };
    CardDefinition::creature(
        JOCASTA_AUTOMATON_AVENGER,
        "Jocasta, Automaton Avenger",
        "{3}",
        &["Robot", "Hero"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                your_commander(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever your commander deals combat damage to a player, put a +1/+1 counter on Jocasta."),
    )
    .with_ability(
        Ability::triggered_from_graveyard(
            // Rule 508.3c: you attack with it, so you control it.
            Trigger::attacks(your_commander().you_control()),
            // Rule 603.4: checked again as it resolves.
            Some(Condition::this_card_in_your_graveyard()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }
                    .named("entered"),
                    // Rule 508.4: it's attacking, but it never attacked.
                    Effect::PutIntoCombatAttacking(Objects::named("entered")),
                ])),
            },
        )
        .with_text("Whenever you attack with your commander, if this card is in your graveyard, you may return it to the battlefield tapped and attacking."),
    )
}
