use crate::helpers::*;
use crate::ids::GROLNOK_THE_OMNIVORE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Grolnok, the Omnivore: Whenever a Frog you control attacks, mill three cards.
// Whenever a permanent card is put into your graveyard from your library, exile it with a croak counter on it.
// You may play lands and cast spells from among cards you own in exile with croak counters on them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GROLNOK_THE_OMNIVORE,
        "Grolnok, the Omnivore",
        "{2}{G}{U}",
        &["Frog"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().subtype("Frog").you_control()),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
        )
        .with_text("Whenever a Frog you control attacks, mill three cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::card_in_graveyard().you_own().any_type(&[
                    CardType::Artifact,
                    CardType::Battle,
                    CardType::Creature,
                    CardType::Enchantment,
                    CardType::Land,
                    CardType::Planeswalker,
                ]),
                FilterZone::Library,
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Triggering).named("exiled"),
                put_counters(Objects::named("exiled"), named("croak"), 1),
            ]),
        )
        .with_text("Whenever a permanent card is put into your graveyard from your library, exile it with a croak counter on it."),
    )
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_exile()
            .you_own()
            .with_counter(named("croak")),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
