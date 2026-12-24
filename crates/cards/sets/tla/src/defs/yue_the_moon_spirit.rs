use crate::ids::YUE_THE_MOON_SPIRIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Yue, the Moon Spirit: Flying, vigilance
// Waterbend {5}, {T}: You may cast a noncreature spell from your hand without paying its mana cost. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YUE_THE_MOON_SPIRIT,
        "Yue, the Moon Spirit",
        "{3}{U}",
        &["Spirit", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying, Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::waterbend("{5}"), Cost::Tap],
            vec![],
            // Rule 608.2g: cast while the ability resolves.
            Effect::seq(vec![
                Effect::ChooseObjects { add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand()
                        .you_own()
                        .not_type(Creature)
                        .not_type(Land),
                    count: mtg_engine_core::effect::Amount::Fixed(1),
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::CastIfAble {
less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                    what: Objects::named("chosen"),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                },
            ]),
        )
        .with_text("Waterbend {5}, {T}: You may cast a noncreature spell from your hand without paying its mana cost."),
    )
}
