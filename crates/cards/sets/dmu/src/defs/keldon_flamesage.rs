use crate::ids::KELDON_FLAMESAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Keldon Flamesage: Enlist
// Whenever this creature attacks, look at the top X cards of your library, where X is this creature's power. You may exile an instant or sorcery card with mana value X or less from among them. Put the rest on the bottom of your library in a random order. You may cast the exiled card without paying its mana cost.
pub fn card() -> CardDefinition {
    // Rule 608.2h: X is its power as the ability resolves.
    let power = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        KELDON_FLAMESAGE,
        "Keldon Flamesage",
        "{2}{R}",
        &["Human", "Shaman"],
        2,
        3,
    )
    .with_ability(Ability::enlist())
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(power()),
                    filter: ObjectFilter::card_in_library()
                        .any_type(&[CardType::Instant, CardType::Sorcery])
                        .max_mana_value_amount(power()),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                }.named("taken"),
                Effect::CastIfAble {
less: 0,
                    what: Objects::named("taken"),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                },
            ]),
        )
        .with_text("Whenever this creature attacks, look at the top X cards of your library, where X is this creature's power. You may exile an instant or sorcery card with mana value X or less from among them. Put the rest on the bottom of your library in a random order. You may cast the exiled card without paying its mana cost."),
    )
}
