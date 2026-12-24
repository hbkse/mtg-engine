use crate::helpers::*;
use crate::ids::THE_DALEK_EMPEROR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// The Dalek Emperor: Affinity for Daleks (This spell costs {1} less to cast for each Dalek you control.)
// Other Daleks you control have haste.
// At the beginning of combat on your turn, each opponent faces a villainous choice — That player sacrifices a creature of their choice, or you create a 3/3 black Dalek artifact creature token with menace.
pub fn card() -> CardDefinition {
    let daleks = || ObjectFilter::permanent().subtype("Dalek").you_control();
    CardDefinition::creature(THE_DALEK_EMPEROR, "The Dalek Emperor", "{5}{B}{R}", &["Dalek"], 6, 6)
        .legendary()
        .also_type(CardType::Artifact)
        .with_ability(Ability::Affinity(ObjectFilter::permanent().subtype("Dalek")))
        .with_ability(Ability::grant(daleks().other(), Keyword::Haste))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::faces_villainous_choice(
                    PlayerRef::EachOpponent,
                    [
                        (
                            "That player sacrifices a creature of their choice",
                            Effect::PlayerSacrifices {
                                player: PlayerRef::ThatPlayer,
                                filter: ObjectFilter::creature(),
                                count: Amount::Fixed(1),
                            },
                        ),
                        (
                            "You create a 3/3 black Dalek artifact creature token with menace",
                            Effect::create_tokens(token("who", token_ids::DALEK), 1),
                        ),
                    ],
                ),
            )
            .with_text("At the beginning of combat on your turn, each opponent faces a villainous choice — That player sacrifices a creature of their choice, or you create a 3/3 black Dalek artifact creature token with menace."),
        )
}
