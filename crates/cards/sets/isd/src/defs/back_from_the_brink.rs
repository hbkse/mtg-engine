use crate::helpers::*;
use crate::ids::BACK_FROM_THE_BRINK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Back from the Brink: Exile a creature card from your graveyard and pay its mana cost: Create a token that's a copy of that card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BACK_FROM_THE_BRINK, "Back from the Brink", "{4}{U}{U}")
        .with_ability(
            Ability::activated_sorcery(
                // Rule 602.2b: the card's mana cost is the ability's.
                vec![Cost::ExilePayingItsManaCost(creature_card_in_your_graveyard())],
                vec![],
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::ExiledForCost,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
},
            )
            .with_text("Exile a creature card from your graveyard and pay its mana cost: Create a token that's a copy of that card. Activate only as a sorcery."),
        )
}
