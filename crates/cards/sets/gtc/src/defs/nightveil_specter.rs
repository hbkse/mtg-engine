use crate::ids::NIGHTVEIL_SPECTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nightveil Specter: Flying
// Whenever this creature deals combat damage to a player, that player exiles the top card of their library.
// You may play lands and cast spells from among cards exiled with this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTVEIL_SPECTER,
        "Nightveil Specter",
        "{U/B}{U/B}{U/B}",
        &["Specter"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::ExileWithSource(Objects::TopOfLibrary {
                of: PlayerRef::Triggering,
                count: Box::new(Amount::Fixed(1)),
            }),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player exiles the top card of their library."),
    )
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_exile().exiled_with_source(),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
