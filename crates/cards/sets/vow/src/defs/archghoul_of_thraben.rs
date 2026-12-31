use crate::helpers::this_or;
use crate::ids::ARCHGHOUL_OF_THRABEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Archghoul of Thraben: Whenever this creature or another Zombie you control dies, look at the top card of your library. If it's a Zombie card, you may reveal it and put it into your hand. If you don't put the card into your hand, you may put it into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHGHOUL_OF_THRABEN,
        "Archghoul of Thraben",
        "{2}{B}",
        &["Zombie", "Cleric"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(this_or(ObjectFilter::permanent().you_control().subtype("Zombie"))),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(1),
                    filter: ObjectFilter::card_in_library().subtype("Zombie"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                // "If you don't put the card into your hand".
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("taken"),
                        n: 0,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::PutIntoGraveyard(Objects::TopOfLibrary {
                            of: PlayerRef::Controller,
                            count: Box::new(Amount::Fixed(1)),
                        })),
                    },
                ),
            ]),
        )
        .with_text("Whenever this creature or another Zombie you control dies, look at the top card of your library. If it's a Zombie card, you may reveal it and put it into your hand. If you don't put the card into your hand, you may put it into your graveyard."),
    )
}
