use crate::helpers::*;
use crate::ids::CITY_OF_BRASS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// City of Brass: Whenever this land becomes tapped, it deals 1 damage to you.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(CITY_OF_BRASS, "City of Brass")
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::attached_self()),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever this land becomes tapped, it deals 1 damage to you."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
