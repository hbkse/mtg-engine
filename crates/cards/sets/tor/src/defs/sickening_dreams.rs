use crate::ids::SICKENING_DREAMS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sickening Dreams: As an additional cost to cast this spell, discard X cards.
// Sickening Dreams deals X damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SICKENING_DREAMS, "Sickening Dreams", "{1}{B}")
        // Rules 107.3a / 601.2b: X announced as it's cast.
        .with_ability(Ability::AdditionalCost(Cost::DiscardX))
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature()),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::X,
            },
        )
}
