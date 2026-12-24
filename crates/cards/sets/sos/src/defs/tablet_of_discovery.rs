use crate::helpers::*;
use crate::ids::TABLET_OF_DISCOVERY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Effect, ManaProduce, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};

// Tablet of Discovery: When this artifact enters, mill a card. You may play that card this turn. (To mill a card, put the top card of your library into your graveyard.)
// {T}: Add {R}.
// {T}: Add {R}{R}. Spend this mana only to cast instant and sorcery spells.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TABLET_OF_DISCOVERY, "Tablet of Discovery", "{2}{R}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }
                .named("milled"),
                Effect::MayPlay {
                    what: Objects::named("milled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms::default(),
                },
            ]))
            .with_text("When this artifact enters, mill a card. You may play that card this turn."),
        )
        .with_ability(Ability::tap_for_mana(Red))
        // Rule 106.6: a spending restriction.
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![Red, Red]),
                    restriction: Some(ManaRestriction {
                        spells: Some(instant_or_sorcery_spell()),
                        abilities_of: None,
                        other_costs: false,
                        equip_abilities: false,
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
        }))
}
