use crate::ids::NOXIOUS_FIELD;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Noxious Field: Enchant land
// Enchanted land has "{T}: This land deals 1 damage to each creature and each player."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NOXIOUS_FIELD,
        "Noxious Field",
        "{1}{B}{B}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            // Rule 113.7a: the land is the source of the damage.
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Each(ObjectFilter::creature()),
                        DamageTo::Players(PlayerRef::EachPlayer),
                    ]),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("{T}: This land deals 1 damage to each creature and each player."),
        ),
    }))
}
