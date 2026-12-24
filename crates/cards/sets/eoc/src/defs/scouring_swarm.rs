use crate::helpers::*;
use crate::ids::SCOURING_SWARM;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scouring Swarm: Flying
// Whenever you sacrifice a land, create a tapped token that's a copy of this creature if seven or more land cards are in your graveyard. Otherwise, create a tapped 1/1 black Insect creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCOURING_SWARM, "Scouring Swarm", "{1}{B}{G}", &["Insect"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                vec![],
                // Rule 608.2h: counted as it resolves.
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Land)
                                .you_own(),
                        ),
                        n: 7,
                    },
                    Effect::CreateTokenCopies { attached_to: None,
                        tapped: true,
                        of: Objects::This,
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                    },
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("eoc", token_ids::INSECT_1_1_BLACK_FLYING)),
                        count: Amount::Fixed(1),
                        tapped: true,
                        counters: vec![],
                        attached_to: None,
                    },
                ),
            )
            .with_text("Whenever you sacrifice a land, create a tapped token that's a copy of this creature if seven or more land cards are in your graveyard. Otherwise, create a tapped 1/1 black Insect creature token with flying."),
        )
}
