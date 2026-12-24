use crate::ids::NISSA_GENESIS_MAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nissa, Genesis Mage: +2: Untap up to two target creatures and up to two target lands.
// −3: Target creature gets +5/+5 until end of turn.
// −10: Look at the top ten cards of your library. You may put any number of creature and/or land cards from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        NISSA_GENESIS_MAGE,
        "Nissa, Genesis Mage",
        "{5}{G}{G}",
        "Nissa",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![
                TargetSpec::creature().up_to(Amount::Fixed(2)),
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .up_to(Amount::Fixed(2))
                    .separate_word(),
            ],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("+2: Untap up to two target creatures and up to two target lands."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::pump(0, 5, 5),
        )
        .with_text("−3: Target creature gets +5/+5 until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(10),
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .any_type(&[CardType::Creature, CardType::Land]),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("−10: Look at the top ten cards of your library. You may put any number of creature and/or land cards from among them onto the battlefield. Put the rest on the bottom of your library in a random order."),
    )
}
