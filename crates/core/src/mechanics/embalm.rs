//! Embalm (rule 702.128): "Embalm [cost]" means "[Cost], Exile this card
//! from your graveyard: Create a token that's a copy of this card, except
//! it's white, it has no mana cost, and it's a Zombie in addition to its
//! other types. Activate only as a sorcery." (702.128a). A keyword that is
//! an activated ability (`Ability::Embalm`, whose form comes from
//! [`activated_form`] through the extension point
//! `mechanics::activated_form`), functioning from the graveyard. Granted
//! with "the embalm cost is equal to its mana cost" it's
//! `KeywordCost::ItsManaCost`, read from the card's mana cost; a card with
//! none has an unpayable cost (118.6), so it can't be activated.

use crate::ability::{Ability, ActivatedAbility, CopyExceptions, Cost, KeywordCost};
use crate::card::CardDefinition;
use crate::effect::{Amount, Effect, Objects};
use crate::mana::{Color, ManaCost};

impl Ability {
    /// Embalm [cost] (rule 702.128a).
    pub fn embalm(cost: &str) -> Ability {
        Ability::Embalm(KeywordCost::Mana(
            ManaCost::parse(cost).expect("bad embalm cost"),
        ))
    }

    /// "[It] gains embalm. The embalm cost is equal to its mana cost"
    /// (rule 702.128a, as a granted ability).
    pub fn embalm_equal_to_mana_cost() -> Ability {
        Ability::Embalm(KeywordCost::ItsManaCost)
    }
}

/// Rule 702.128a: the activated ability embalm stands for, on `card` (its
/// characteristics now, for a cost equal to its mana cost).
pub fn activated_form(ability: &Ability, card: &CardDefinition) -> Option<ActivatedAbility> {
    let Ability::Embalm(cost) = ability else {
        return None;
    };
    // Rule 118.6: no mana cost, no payable embalm cost.
    let mana = cost.for_card(card)?;
    Some(ActivatedAbility {
        text: Some(format!("Embalm {mana}")),
        sorcery_speed: true,
        from_graveyard: true,
        ..ActivatedAbility::new(
            vec![Cost::Mana(mana), Cost::ExileThis],
            vec![],
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::This,
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions {
                    set_colors: Some(vec![Color::White]),
                    no_mana_cost: true,
                    add_subtypes: vec!["Zombie".to_string()],
                    ..Default::default()
                },
                tapped: false,
            },
        )
    })
}

/// Rule 702.128b: whether the ability resolving in `ctx` is an embalm
/// ability (a token it creates is "embalmed"): the ability of its source
/// (as it is, or as it last existed, 113.7a) at its index is embalm.
pub(crate) fn resolving_embalm(
    s: &crate::state::GameState,
    ctx: &crate::state::ResolutionContext,
) -> bool {
    let Some(index) = ctx.ability_index.filter(|_| !ctx.spell) else {
        return false;
    };
    let abilities = match s.object(ctx.source) {
        Some(_) => s.ability_list(ctx.source),
        None => s
            .last_known
            .get(&ctx.source)
            .map(|o| crate::state::AbilityList::of(o.card.clone()))
            .unwrap_or_default(),
    };
    matches!(abilities.get(index), Some(Ability::Embalm(_)))
}
