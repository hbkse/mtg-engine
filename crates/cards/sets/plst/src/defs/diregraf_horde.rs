use crate::helpers::*;
use crate::ids::DIREGRAF_HORDE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Diregraf Horde: When this creature enters, create two 2/2 black Zombie creature tokens with decayed. When you do, exile up to two target cards from graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIREGRAF_HORDE, "Diregraf Horde", "{4}{B}", &["Zombie"], 3, 4).with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::create_tokens(token("mid", token_ids::ZOMBIE_2_2_BLACK_DECAYED), 2),
            Effect::ReflexiveTrigger {
                targets: vec![
                    TargetSpec::object(ObjectFilter::card_in_graveyard()).up_to(Amount::Fixed(2)),
                ],
                effect: Box::new(Effect::Exile {
                    what: Objects::EachTarget,
                    until_source_leaves: false,
                }),
            },
        ]))
        .with_text("When this creature enters, create two 2/2 black Zombie creature tokens with decayed. When you do, exile up to two target cards from graveyards."),
    )
}
