use crate::ids::DAMPING_SPHERE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Damping Sphere: If a land is tapped for two or more mana, it produces {C} instead of any other type and amount.
// Each spell a player casts costs {1} more to cast for each other spell that player has cast this turn.
pub fn card() -> CardDefinition {
    // Rule 601.2f: the spell being cast isn't counted yet (it became cast
    // at 601.2i, after its cost was determined); spells cast before the
    // Sphere was out count (ruling). Two-player: "that player" is you for
    // your spells and your opponent for theirs.
    let increase = |spells: ObjectFilter, who: Who| {
        Ability::Static(StaticAbility::CostIncreaseBy {
            spells,
            amount: Amount::CountEvents {
                event: EventFilter::cast(who, ObjectFilter::spell()),
                window: Window::ThisTurn,
            },
        })
    };
    CardDefinition::artifact(DAMPING_SPHERE, "Damping Sphere", "{2}")
        // Rules 106.12b / 614.1a.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::tapped_for_mana(
                ObjectFilter::permanent().with_type(CardType::Land),
            )
            .producing_at_least(2),
            instead: Instead::Produces(vec![ManaType::Colorless]),
        }))
        .with_ability(increase(ObjectFilter::spell().you_control(), Who::You))
        .with_ability(increase(
            ObjectFilter::spell().opponent_controls(),
            Who::Opponent,
        ))
}
