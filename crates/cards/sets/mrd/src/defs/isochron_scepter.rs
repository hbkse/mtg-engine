use crate::ids::ISOCHRON_SCEPTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Isochron Scepter: Imprint — When this artifact enters, you may exile an instant card with mana value 2 or less from your hand.
// {2}, {T}: You may copy the exiled card. If you do, you may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ISOCHRON_SCEPTER, "Isochron Scepter", "{2}")
        .with_ability(
            Ability::when_enters(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .with_type(CardType::Instant)
                    .max_mana_value(2),
                min: 0,
                max: 1,
                destination: CardDestination::ExileWithSource,
                rest: RestDestination::Stay,
                together: vec![],
            })
            .with_text("Imprint — When this artifact enters, you may exile an instant card with mana value 2 or less from your hand."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{2}").unwrap()), Cost::Tap],
                vec![],
                // Rules 707.12 / 112.1b: the copy is cast as this
                // resolves (declining the cast is declining the copy).
                Effect::Optional {
                    effect: Box::new(Effect::cast_copy_of(Objects::ExiledWithThis, true)),
                },
            )
            .with_text("{2}, {T}: You may copy the exiled card. If you do, you may cast the copy without paying its mana cost."),
        )
}
