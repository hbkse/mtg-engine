use crate::ids::COUNTERLASH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality, TargetSpec};

// Counterlash: Counter target spell. You may cast a spell that shares a card type with it from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COUNTERLASH, "Counterlash", "{4}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0).named("countered"),
            Effect::CastIfAble {
                less: 0,
                what: Objects::Matching(ObjectFilter::card_in_hand().you_own().shares(
                    SharedQuality::CardType,
                    ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("countered")),
                )),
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
}
