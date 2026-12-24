use crate::ids::DEN_PROTECTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Den Protector: Creatures with power less than this creature's power can't block it.
// Megamorph {1}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
// When this creature is turned face up, return target card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEN_PROTECTOR, "Den Protector", "{1}{G}", &["Human", "Warrior"], 2, 1)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        // Rule 509.1b: power less than this creature's power, as it is now.
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power_amount(Amount::Plus(
            Box::new(Amount::Quantity { of: Objects::This, what: Quantity::Power }),
            -1,
        ))),
    }))
    .with_ability(Ability::megamorph("{1}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature is turned face up, return target card from your graveyard to your hand."),
    )
}
