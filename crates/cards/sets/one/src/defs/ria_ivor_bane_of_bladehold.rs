use crate::helpers::*;
use crate::ids::RIA_IVOR_BANE_OF_BLADEHOLD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Ria Ivor, Bane of Bladehold: Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
// At the beginning of combat on your turn, the next time target creature would deal combat damage to one or more players this combat, prevent that damage. If damage is prevented this way, create that many 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and "This token can't block."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIA_IVOR_BANE_OF_BLADEHOLD,
        "Ria Ivor, Bane of Bladehold",
        "{2}{W}{B}",
        &["Phyrexian", "Knight"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::battle_cry())
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature()],
            // Rule 615.8: "the next time"; "this combat": until end of
            // combat (rule 511.2). The damage prevented is the number of Mites.
            Effect::UntilEndOfCombat(Box::new(
                DamageShield::to(DamageTo::Players(PlayerRef::EachPlayer))
                    .from(Objects::Target(0))
                    .combat()
                    .next_time()
                    .then(Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("one", token_ids::PHYREXIAN_MITE),
                        Amount::EventAmount,
                    ))
                    .effect(),
            )),
        )
        .with_text("At the beginning of combat on your turn, the next time target creature would deal combat damage to one or more players this combat, prevent that damage. If damage is prevented this way, create that many 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and \"This token can't block.\""),
    )
}
