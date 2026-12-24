use crate::helpers::*;
use crate::ids::JOURNEY_TO_ETERNITY_ATZAL_CAVE_OF_ETERNITY;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Journey to Eternity: Enchant creature you control
// When enchanted creature dies, return it to the battlefield under your control, then return this card to the battlefield transformed under your control.
// // Atzal, Cave of Eternity: (Transforms from Journey to Eternity.)
// {T}: Add one mana of any color.
// {3}{B}{G}, {T}: Return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        JOURNEY_TO_ETERNITY_ATZAL_CAVE_OF_ETERNITY,
        "Journey to Eternity",
        "{1}{B}{G}",
        creatures_you_control(),
    )
    .legendary()
    .with_ability(
        // Rule 400.7f: the Aura is found in the graveyard.
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Triggering,
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                },
                Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::Controller, None),
            ]),
        )
        .with_text("When enchanted creature dies, return it to the battlefield under your control, then return this card to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::land(
            JOURNEY_TO_ETERNITY_ATZAL_CAVE_OF_ETERNITY,
            "Atzal, Cave of Eternity",
        )
        .legendary()
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{B}{G}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Creature),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            )
            .with_text("{3}{B}{G}, {T}: Return target creature card from your graveyard to the battlefield."),
        ),
    )
}
