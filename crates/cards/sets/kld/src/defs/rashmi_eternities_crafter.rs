use crate::ids::RASHMI_ETERNITIES_CRAFTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rashmi, Eternities Crafter: Whenever you cast your first spell each turn, reveal the top card of your library. You may cast it without paying its mana cost if it's a spell with lesser mana value. If you don't cast it, put it into your hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        RASHMI_ETERNITIES_CRAFTER,
        "Rashmi, Eternities Crafter",
        "{2}{G}{U}",
        &["Elf", "Druid"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 1),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::exile(top()).named("exiled"),
                // "A spell with lesser mana value" than the spell that
                // triggered this.
                Effect::CastIfAble {
less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    // "If it's a spell with lesser mana value": the spell as
                    // cast (601.3, 716.3), not the card.
                    spell_max_mana_value: Some(Amount::Plus(
                        Box::new(Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::ManaValue,
                        }),
                        -1,
                    )),
                    spells: None,
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .among(Objects::named("exiled"))
                            .not_type(CardType::Land),
                    ),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                },
                Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Exile).among(Objects::named("exiled")),
                )),
            ]),
        )
        .with_text("Whenever you cast your first spell each turn, reveal the top card of your library. You may cast it without paying its mana cost if it's a spell with lesser mana value. If you don't cast it, put it into your hand."),
    )
}
