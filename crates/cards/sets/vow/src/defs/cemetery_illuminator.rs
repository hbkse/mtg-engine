use crate::ids::CEMETERY_ILLUMINATOR;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Cemetery Illuminator: Flying
// Whenever this creature enters or attacks, exile a card from a graveyard.
// You may look at the top card of your library any time.
// Once each turn, you may cast a spell from the top of your library if it shares a card type with a card exiled with this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEMETERY_ILLUMINATOR,
        "Cemetery Illuminator",
        "{1}{U}{U}",
        &["Spirit"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard(),
                    count: Amount::Fixed(1),
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::ExileWithSource(Objects::named("chosen")),
            ]),
        )
        .with_text("Whenever this creature enters or attacks, exile a card from a graveyard."),
    )
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .top_of_library()
            .shares(
                SharedQuality::CardType,
                ObjectFilter::card_in_exile().exiled_with_source(),
            ),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::PermissionUnusedThisTurn),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
