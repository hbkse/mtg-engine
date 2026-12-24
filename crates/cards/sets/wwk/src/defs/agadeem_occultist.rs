use crate::helpers::*;
use crate::ids::AGADEEM_OCCULTIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Agadeem Occultist: {T}: Put target creature card from an opponent's graveyard onto the battlefield under your control if its mana value is less than or equal to the number of Allies you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AGADEEM_OCCULTIST, "Agadeem Occultist", "{2}{B}", &["Human", "Shaman", "Ally"], 0, 2).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .owned_by(ControllerFilter::Opponent),
            )],
            // Rule 608.2c: the mana value is checked as it resolves.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::card_in_graveyard().max_mana_value_amount(count(
                        ObjectFilter::creature().you_control().subtype("Ally"),
                    )),
                },
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                },
            ),
        )
        .with_text("{T}: Put target creature card from an opponent's graveyard onto the battlefield under your control if its mana value is less than or equal to the number of Allies you control."),
    )
}
