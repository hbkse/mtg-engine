use crate::helpers::*;
use crate::ids::DETRITIVORE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Detritivore: Detritivore's power and toughness are each equal to the number of nonbasic land cards in your opponents' graveyards.
// Suspend X—{X}{3}{R}. X can't be 0. (Rather than cast this card from your hand, you may pay {X}{3}{R} and exile it with X time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
// Whenever a time counter is removed from this card while it's exiled, destroy target nonbasic land.
pub fn card() -> CardDefinition {
    let basic = || ObjectFilter::in_zone(FilterZone::Any).supertype(Supertype::Basic);
    let nonbasic_land_cards = || {
        count(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Land)
                .except(basic())
                .owned_by(ControllerFilter::Opponent),
        )
    };
    CardDefinition::creature(DETRITIVORE, "Detritivore", "{2}{R}{R}", &["Lhurgoyf"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability, in every zone.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: nonbasic_land_cards(),
                toughness: nonbasic_land_cards(),
            },
        ))
        .suspend_x("{X}{3}{R}")
        .with_ability(
            Ability::triggered_in_exile(
                Trigger::a_counter_removed(ObjectFilter::card_in_exile().this(), CounterKind::time()),
                None,
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .except(basic()),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("Whenever a time counter is removed from this card while it's exiled, destroy target nonbasic land."),
        )
}
