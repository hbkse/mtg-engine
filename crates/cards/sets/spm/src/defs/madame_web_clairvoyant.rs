use crate::ids::MADAME_WEB_CLAIRVOYANT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Madame Web, Clairvoyant: You may look at the top card of your library any time.
// You may cast Spider spells and noncreature spells from the top of your library.
// Whenever you attack, you may mill a card. (You may put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    let in_library = || ObjectFilter::in_zone(FilterZone::Library);
    CardDefinition::creature(
        MADAME_WEB_CLAIRVOYANT,
        "Madame Web, Clairvoyant",
        "{4}{U}{U}",
        &["Mutant", "Advisor"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_own()
            .top_of_library()
            .any_of(vec![
                in_library().subtype("Spider"),
                in_library().not_type(Creature),
            ]),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }),
            },
        )
        .with_text("Whenever you attack, you may mill a card."),
    )
}
