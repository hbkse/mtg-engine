use crate::ids::GREENBELT_RAMPAGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};

// Greenbelt Rampager: When this creature enters, pay {E}{E} (two energy counters). If you can't, return this creature to its owner's hand and you get {E}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GREENBELT_RAMPAGER, "Greenbelt Rampager", "{G}", &["Elephant"], 3, 4).with_ability(
        // Rules 107.14 / 118.3: paid if it can be (its ruling: with two,
        // you have to pay; with one, you can't).
        Ability::when_enters(Effect::if_else(
            Condition::AmountAtLeast {
                amount: Amount::energy(PlayerRef::Controller),
                n: 2,
            },
            Effect::pay_energy(PlayerRef::Controller, 2),
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::This),
                Effect::energy(PlayerRef::Controller, 1),
            ]),
        ))
        .with_text("When this creature enters, pay {E}{E} (two energy counters). If you can't, return this creature to its owner's hand and you get {E}."),
    )
}
