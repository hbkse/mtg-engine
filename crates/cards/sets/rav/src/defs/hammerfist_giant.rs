use crate::ids::HAMMERFIST_GIANT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hammerfist Giant: {T}: This creature deals 4 damage to each creature without flying and each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAMMERFIST_GIANT,
        "Hammerfist Giant",
        "{4}{R}{R}",
        &["Giant", "Warrior"],
        5,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            // Rule 120.3: all at once.
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (
                        DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                        Amount::Fixed(4),
                    ),
                    (DamageTo::Players(PlayerRef::EachPlayer), Amount::Fixed(4)),
                ],
            ),
        )
        .with_text(
            "{T}: This creature deals 4 damage to each creature without flying and each player.",
        ),
    )
}
