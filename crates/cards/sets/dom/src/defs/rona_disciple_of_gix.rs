use crate::helpers::*;
use crate::ids::RONA_DISCIPLE_OF_GIX;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rona, Disciple of Gix: When Rona enters, you may exile target historic card from your graveyard. (Artifacts, legendaries, and Sagas are historic.)
// You may cast spells from among cards exiled with Rona.
// {4}, {T}: Exile the top card of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RONA_DISCIPLE_OF_GIX,
        "Rona, Disciple of Gix",
        "{1}{U}{B}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().historic(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ExileWithSource(Objects::Target(0))),
            },
        )
        .with_text("When Rona enters, you may exile target historic card from your graveyard."),
    )
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_exile().exiled_with_source(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::ExileWithSource(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            }),
        )
        .with_text("{4}, {T}: Exile the top card of your library."),
    )
}
