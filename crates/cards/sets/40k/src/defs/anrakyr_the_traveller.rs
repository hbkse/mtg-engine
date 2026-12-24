use crate::ids::ANRAKYR_THE_TRAVELLER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, OfferedCost, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Anrakyr the Traveller: Lord of the Pyrrhian Legions — Whenever Anrakyr the Traveller attacks, you may cast an artifact spell from your hand or graveyard by paying life equal to its mana value rather than paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANRAKYR_THE_TRAVELLER,
        "Anrakyr the Traveller",
        "{4}{B}",
        &["Necron"],
        4,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Rules 118.9 / 608.2g: cast as the ability resolves, only for the life;
            // which spell it is, is judged as it's cast (601.2b).
            Effect::CastIfAble {
                what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::card_in_hand().you_own(),
                    ObjectFilter::card_in_graveyard().you_own(),
                ])),
                player: PlayerRef::Controller,
                free: false,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: Some(OfferedCost::rather_than_mana_cost(vec![
                    Cost::PayLifeAmount(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::ManaValue,
                    }),
                ])),
                any_mana: false,
                less: 0,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
            },
        )
        .with_text("Lord of the Pyrrhian Legions — Whenever Anrakyr the Traveller attacks, you may cast an artifact spell from your hand or graveyard by paying life equal to its mana value rather than paying its mana cost."),
    )
}
