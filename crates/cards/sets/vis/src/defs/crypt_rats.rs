use crate::helpers::*;
use crate::ids::CRYPT_RATS;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Crypt Rats: {X}: This creature deals X damage to each creature and each player. Spend only black mana on X.
pub fn card() -> CardDefinition {
    let mut ability = ActivatedAbility::new(
        vec![mana("{X}")],
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature()),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::X,
        },
    );
    // Rules 107.3 / 601.2h.
    ability.x_color = Some(Color::Black.into());
    CardDefinition::creature(CRYPT_RATS, "Crypt Rats", "{2}{B}", &["Rat"], 1, 1).with_ability(
        Ability::Activated(ability).with_text(
            "{X}: This creature deals X damage to each creature and each player. Spend only black mana on X.",
        ),
    )
}
