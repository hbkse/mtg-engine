use crate::ids::SPHINX_OF_FORGOTTEN_LORE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sphinx of Forgotten Lore: Flash. Flying. Whenever this creature attacks, target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to that card's mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_FORGOTTEN_LORE,
        "Sphinx of Forgotten Lore",
        "{2}{U}{U}",
        &["Sphinx"],
        3,
        3,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(Ability::triggered(
        Trigger::this_attacks(),
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_control()
                .any_type(&[Instant, Sorcery]),
        )],
        Effect::GainFlashbackForManaCost {
            what: Objects::Target(0),
        },
    ).with_text("Whenever this creature attacks, target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to that card's mana cost. (You may cast that card from your graveyard for its flashback cost. Then exile it.)"))
}
