use crate::helpers::*;
use crate::ids::MANHOLE_COVER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Manhole Cover: Flash (You may cast this spell any time you could cast an instant.)
// When this artifact enters, target creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
// {2}, Sacrifice this artifact: Target player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MANHOLE_COVER, "Manhole Cover", "{2}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            )
            .with_text("When this artifact enters, target creature gains indestructible until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![TargetSpec::player()],
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{2}, Sacrifice this artifact: Target player draws a card."),
        )
}
