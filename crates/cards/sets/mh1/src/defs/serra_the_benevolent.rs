use crate::helpers::*;
use crate::ids::SERRA_THE_BENEVOLENT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Serra the Benevolent: +2: Creatures you control with flying get +1/+1 until end of turn.
// −3: Create a 4/4 white Angel creature token with flying and vigilance.
// −6: You get an emblem with "If you control a creature, damage that would reduce your life total to less than 1 reduces it to 1 instead."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        SERRA_THE_BENEVOLENT,
        "Serra the Benevolent",
        "{2}{W}{W}",
        "Serra",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            // Rule 611.2c: the creatures are fixed as it resolves.
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().with_keyword(Keyword::Flying)),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("+2: Creatures you control with flying get +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::create_tokens(token("mh1", token_ids::ANGEL_4_4_WHITE_FLYING_VIGILANCE), 1),
        )
        .with_text("−3: Create a 4/4 white Angel creature token with flying and vigilance."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::as_long_as(
                    you_control_one(ObjectFilter::creature()),
                    // Rules 614.1a / 120.3a.
                    StaticAbility::Replace {
                        event: ProposedEvent::damage_to_player(Who::You, None, None),
                        instead: Instead::ReducesLifeTotalTo(1),
                    },
                )],
            },
        )
        .with_text("−6: You get an emblem with \"If you control a creature, damage that would reduce your life total to less than 1 reduces it to 1 instead.\""),
    )
}
