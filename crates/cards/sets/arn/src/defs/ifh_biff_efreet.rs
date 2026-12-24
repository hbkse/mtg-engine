use crate::helpers::*;
use crate::ids::IFH_BIFF_EFREET;
use mtg_engine_core::ability::{Ability, Activator, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ifh-Bíff Efreet: Flying
// {G}: This creature deals 1 damage to each creature with flying and each player. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IFH_BIFF_EFREET,
        "Ifh-Bíff Efreet",
        "{2}{G}{G}",
        &["Efreet"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::Fixed(1),
            },
        )
        .activated_by(Activator::AnyPlayer)
        .with_text("{G}: This creature deals 1 damage to each creature with flying and each player. Any player may activate this ability."),
    )
}
