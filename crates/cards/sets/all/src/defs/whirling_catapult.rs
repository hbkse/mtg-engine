use crate::helpers::*;
use crate::ids::WHIRLING_CATAPULT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Whirling Catapult: {2}, Exile the top two cards of your library: This artifact deals 1 damage to each creature with flying and each player.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WHIRLING_CATAPULT, "Whirling Catapult", "{4}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::ExileTopOfLibrary(2)],
            vec![],
            // Rule 120.4d: one instruction, all at once.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{2}, Exile the top two cards of your library: This artifact deals 1 damage to each creature with flying and each player."),
    )
}
