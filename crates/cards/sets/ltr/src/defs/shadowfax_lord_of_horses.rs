use crate::ids::SHADOWFAX_LORD_OF_HORSES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Shadowfax, Lord of Horses: Horses you control have haste. (They can attack and {T} as soon as they come under your control.)
// Whenever Shadowfax attacks, you may put a creature card with lesser power from your hand onto the battlefield tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADOWFAX_LORD_OF_HORSES,
        "Shadowfax, Lord of Horses",
        "{3}{R}{W}",
        &["Horse"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Horse").you_control(),
        Keyword::Haste,
    ))
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            // "You may": choosing none puts nothing onto the battlefield.
            Effect::ChooseObjects {
                add_to_chosen: false,
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_hand()
                    .you_own()
                    .with_type(CardType::Creature)
                    .max_power_amount(Amount::Plus(
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        }),
                        -1,
                    )),
                count: Amount::Fixed(1),
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            }
            .named("entered"),
            // Rule 508.4: it was never declared as an attacker.
            Effect::PutIntoCombatAttacking(Objects::named("entered")),
        ]))
        .with_text("Whenever Shadowfax attacks, you may put a creature card with lesser power from your hand onto the battlefield tapped and attacking."),
    )
}
