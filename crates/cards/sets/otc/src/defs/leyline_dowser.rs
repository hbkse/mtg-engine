use crate::helpers::*;
use crate::ids::LEYLINE_DOWSER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Leyline Dowser: {1}, {T}: Mill a card. You may put an instant or sorcery card milled this way into your hand.
// Tap an untapped legendary creature you control: Untap this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LEYLINE_DOWSER, "Leyline Dowser", "{2}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    }
                    .named("milled"),
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .any_type(&[CardType::Instant, CardType::Sorcery])
                            .among(Objects::named("milled")),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("{1}, {T}: Mill a card. You may put an instant or sorcery card milled this way into your hand."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(
                    creatures_you_control()
                        .supertype(Supertype::Legendary)
                        .tapped(false),
                    1,
                )],
                vec![],
                Effect::Untap(Objects::This),
            )
            .with_text("Tap an untapped legendary creature you control: Untap this artifact."),
        )
}
