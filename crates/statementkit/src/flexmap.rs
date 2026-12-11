//! FLEX export vocabulary: frozen element/attribute tables (plan
//! D4/D5/D6/D10). Provenance: element/attribute vocabulary of the
//! vendor's published export schema, audited against in-place
//! structural inspection; no statement values. Unseen names fall back
//! to Title-Cased camel words so drift stays visible in `files()`.

const SECTIONS: [(&str, &str); 79] = [
    ("AccountInformation", "Account Information"),
    ("CFDCharges", "CFD Charges"),
    ("CashReport", "Cash Report"),
    ("CashReportCurrency", "Cash Report Currency"),
    ("CashTransaction", "Cash Transaction"),
    ("CashTransactions", "Cash Transactions"),
    ("ChangeInDividendAccrual", "Change in Dividend Accrual"),
    ("ChangeInDividendAccruals", "Change in Dividend Accruals"),
    ("ChangeInNAV", "Change in NAV"),
    ("ChangeInPositionValue", "Change in Position Value"),
    ("ChangeInPositionValues", "Change in Position Values"),
    ("CommissionCredits", "Commission Credits"),
    ("ComplexPositions", "Complex Positions"),
    ("CorporateAction", "Corporate Action"),
    ("CorporateActions", "Corporate Actions"),
    ("DebitCardActivities", "Debit Card Activities"),
    ("DepositsOnHold", "Deposits on Hold"),
    (
        "EquitySummaryByReportDateInBase",
        "Equity Summary By Report Date in Base",
    ),
    ("EquitySummaryInBase", "Net Asset Value"),
    (
        "FIFOPerformanceSummaryInBase",
        "Realized & Unrealized Performance Summary",
    ),
    (
        "FIFOPerformanceSummaryUnderlying",
        "Realized & Unrealized Performance Summary",
    ),
    (
        "FdicInsuredDepositsByBank",
        "Insured Bank Deposit Sweep Program - By Bank",
    ),
    (
        "FdicInsuredDepositsByBankEntry",
        "FDIC Insured Deposits By Bank Entry",
    ),
    ("FxPosition", "FX Position"),
    ("FxPositions", "Forex Balances"),
    ("FxTransaction", "FX Transaction"),
    ("FxTransactions", "FX Transactions"),
    ("HKIPOOpenSubscriptions", "HKIPO Open Subscriptions"),
    ("HKIPOSubscriptionActivity", "HKIPO Subscription Activity"),
    ("HardToBorrowDetail", "Borrow Fee Details"),
    ("HardToBorrowDetails", "Borrow Fee Details"),
    ("IBGNoteTransactions", "IBG Note Transactions"),
    (
        "IncentiveCouponAccrualDetails",
        "Incentive Coupon Accrual Details",
    ),
    ("Interest", "Interest"),
    ("InterestAccruals", "Interest Accruals"),
    ("InterestAccrualsCurrency", "Interest Accruals Currency"),
    (
        "MTDYTDPerformanceSummary",
        "Month & Year to Date Performance Summary",
    ),
    (
        "MTDYTDPerformanceSummaryUnderlying",
        "MTDYTD Performance Summary Underlying",
    ),
    (
        "MTMPerformanceSummaryInBase",
        "Mark-to-Market Performance Summary",
    ),
    (
        "MTMPerformanceSummaryUnderlying",
        "MTM Performance Summary Underlying",
    ),
    ("MutualFundDividendDetails", "Mutual Fund Dividend Details"),
    ("NetStockPosition", "Net Stock Position"),
    ("NetStockPositionSummary", "Net Stock Position Summary"),
    ("OpenDividendAccrual", "Open Dividend Accrual"),
    ("OpenDividendAccruals", "Open Dividend Accruals"),
    ("OpenPosition", "Open Position"),
    ("OpenPositions", "Open Positions"),
    ("OptionEAE", "Option Exercises Assignments and Expirations"),
    ("PendingExcercises", "Pending Exercises"),
    ("PriorPeriodPosition", "Prior Period Position"),
    ("PriorPeriodPositions", "Prior Period Positions"),
    ("RoutingCommissions", "Routing Commissions"),
    ("SLBActivities", "Securities Lending Activities"),
    ("SLBActivity", "Lending Activity"),
    ("SLBCollateral", "Lending Collateral"),
    ("SLBCollaterals", "Securities Lending Collateral"),
    ("SLBFee", "Lending Fee"),
    ("SLBFees", "Securities Lending Fees"),
    ("SLBOpenContract", "Lending Open Contract"),
    ("SLBOpenContracts", "Securities Lending Open Contracts"),
    ("SalesTaxes", "Sales Taxes"),
    ("SecuritiesInfo", "Financial Instrument Information"),
    ("SecurityInfo", "Security Info"),
    ("SoftDollars", "Soft Dollars"),
    ("StakingActivities", "Staking Activities"),
    ("StatementOfFundsLine", "Statement of Funds Line"),
    ("StmtFunds", "Statement of Funds"),
    ("StockGrantActivities", "Stock Grant Activities"),
    ("TierInterestDetail", "Tier Interest Detail"),
    ("TierInterestDetails", "Tiered Interest Details"),
    ("Trade", "Trade"),
    ("TradeTransfers", "Trade Transfers"),
    ("Trades", "Trades"),
    ("TransactionTaxes", "Transaction Taxes"),
    ("Transfers", "Transfers"),
    ("UnbookedTrades", "Unbooked Trades"),
    ("UnbundledCommissionDetail", "Unbundled Commission Detail"),
    ("UnbundledCommissionDetails", "Unbundled Commission Details"),
    ("UnsettledTransfers", "Unsettled Transfers"),
];

static FIELDS: [(&str, &str); 637] = [
    ("accountCapabilities", "Account Capabilities"),
    ("accountId", "Account"),
    ("accountRepName", "Account Representative"),
    ("accountRepPhone", "Representative Phone"),
    ("accountTransfers", "Account Transfers"),
    ("accountTransfersCom", "Account Transfers Com"),
    ("accountTransfersMTD", "Account Transfers MTD"),
    ("accountTransfersSec", "Account Transfers Sec"),
    ("accountTransfersYTD", "Account Transfers YTD"),
    ("accountType", "Account Type"),
    ("accrualReversal", "Accrual Reversal"),
    ("accruedInt", "Accrued Interest"),
    ("acctAlias", "Account Alias"),
    ("actionDescription", "Action Description"),
    ("actionID", "Action ID"),
    ("activityCode", "Activity Code"),
    ("activityDescription", "Activity Description"),
    ("advisorFees", "Advisor Fees"),
    ("advisorFeesCom", "Advisor Fees Com"),
    ("advisorFeesMTD", "Advisor Fees MTD"),
    ("advisorFeesSec", "Advisor Fees Sec"),
    ("advisorFeesYTD", "Advisor Fees YTD"),
    ("amount", "Amount"),
    ("assetCategory", "Asset Category"),
    ("assetTransfers", "Asset Transfers"),
    ("availableForTradingDate", "Available for Trading Date"),
    ("balance", "Balance"),
    ("balanceThreshold", "Tier Threshold"),
    ("basePrice", "Base Price"),
    ("beneficiaryDesignations", "Beneficiary Designations"),
    ("billPay", "Bill Pay"),
    ("billPayCom", "Bill Pay Com"),
    ("billPayMTD", "Bill Pay MTD"),
    ("billPaySec", "Bill Pay Sec"),
    ("billPayYTD", "Bill Pay YTD"),
    ("billableCommissions", "Billable Commissions"),
    ("billableCommissionsCom", "Billable Commissions Com"),
    ("billableCommissionsMTD", "Billable Commissions MTD"),
    ("billableCommissionsSec", "Billable Commissions Sec"),
    ("billableCommissionsYTD", "Billable Commissions YTD"),
    ("billableSalesTax", "Billable Sales Tax"),
    ("billableSalesTaxCom", "Billable Sales Tax Com"),
    ("billableSalesTaxMTD", "Billable Sales Tax MTD"),
    ("billableSalesTaxSec", "Billable Sales Tax Sec"),
    ("billableSalesTaxYTD", "Billable Sales Tax YTD"),
    ("bondInterest", "Bond Interest"),
    (
        "bondInterestAccrualsComponent",
        "Bond Interest Accruals Component",
    ),
    (
        "bondInterestAccrualsComponentLong",
        "Bond Interest Accruals Component Long",
    ),
    (
        "bondInterestAccrualsComponentShort",
        "Bond Interest Accruals Component Short",
    ),
    ("bondInterestCom", "Bond Interest Com"),
    ("bondInterestMTD", "Bond Interest MTD"),
    ("bondInterestSec", "Bond Interest Sec"),
    ("bondInterestYTD", "Bond Interest YTD"),
    ("bonds", "Bonds"),
    ("bondsLong", "Bonds Long"),
    ("bondsShort", "Bonds Short"),
    ("borrowFee", "Borrow Fee"),
    ("borrowFeeRate", "Borrow Rate"),
    ("brokerCashComponent", "Broker Cash Component"),
    ("brokerCashComponentLong", "Broker Cash Component Long"),
    ("brokerCashComponentShort", "Broker Cash Component Short"),
    ("brokerClearingCharge", "Clearing Commission"),
    ("brokerExecutionCharge", "Execution Commission"),
    ("brokerFees", "Broker Fees"),
    (
        "brokerFeesAccrualsComponent",
        "Broker Fees Accruals Component",
    ),
    (
        "brokerFeesAccrualsComponentLong",
        "Broker Fees Accruals Component Long",
    ),
    (
        "brokerFeesAccrualsComponentShort",
        "Broker Fees Accruals Component Short",
    ),
    ("brokerFeesCom", "Broker Fees Com"),
    ("brokerFeesMTD", "Broker Fees MTD"),
    ("brokerFeesSec", "Broker Fees Sec"),
    ("brokerFeesYTD", "Broker Fees YTD"),
    ("brokerInterest", "Broker Interest"),
    (
        "brokerInterestAccrualsComponent",
        "Broker Interest Accruals Component",
    ),
    (
        "brokerInterestAccrualsComponentLong",
        "Broker Interest Accruals Component Long",
    ),
    (
        "brokerInterestAccrualsComponentShort",
        "Broker Interest Accruals Component Short",
    ),
    ("brokerInterestCom", "Broker Interest Com"),
    ("brokerInterestMTD", "Broker Interest MTD"),
    ("brokerInterestSec", "Broker Interest Sec"),
    ("brokerInterestYTD", "Broker Interest YTD"),
    ("brokerageOrderID", "Client Order ID"),
    ("buySell", "Buy/Sell"),
    ("carbonCredits", "Carbon Credits"),
    ("carbonCreditsCom", "Carbon Credits Com"),
    ("carbonCreditsMTD", "Carbon Credits MTD"),
    ("carbonCreditsSec", "Carbon Credits Sec"),
    ("carbonCreditsYTD", "Carbon Credits YTD"),
    ("carryCharge", "Carry Charge"),
    ("cash", "Cash"),
    ("cashLong", "Cash Long"),
    ("cashSettlingMtm", "Cash Settling MTM"),
    ("cashSettlingMtmCom", "Cash Settling MTM (Com)"),
    ("cashSettlingMtmMTD", "Cash Settling MTM MTD"),
    ("cashSettlingMtmSec", "Cash Settling MTM Sec"),
    ("cashSettlingMtmYTD", "Cash Settling MTM YTD"),
    ("cashShort", "Cash Short"),
    ("cfdCharges", "CFD Charges"),
    ("cfdChargesCom", "CFD Charges Com"),
    ("cfdChargesMTD", "CFD Charges MTD"),
    ("cfdChargesSec", "CFD Charges Sec"),
    ("cfdChargesYTD", "CFD Charges YTD"),
    ("cfdUnrealizedPl", "CFD Unrealized P/L"),
    ("cfdUnrealizedPlLong", "CFD Unrealized P/L Long"),
    ("cfdUnrealizedPlShort", "CFD Unrealized P/L Short"),
    ("cgtWithholdingAccruals", "CGT Withholding Accruals"),
    (
        "cgtWithholdingAccrualsLong",
        "CGT Withholding Accruals Long",
    ),
    (
        "cgtWithholdingAccrualsShort",
        "CGT Withholding Accruals Short",
    ),
    ("changeInBrokerFeeAccruals", "Change in Broker Fee Accruals"),
    (
        "changeInCGTWithholdingAccruals",
        "Change in CGT Withholding Accruals",
    ),
    ("changeInDividendAccruals", "Change in Dividend Accruals"),
    (
        "changeInIncentiveCouponAccruals",
        "Change in Incentive Coupon Accruals",
    ),
    ("changeInInterestAccruals", "Change in Interest Accruals"),
    (
        "changeInLiteSurchargeAccruals",
        "Change in Lite Surcharge Accruals",
    ),
    ("changeInPrice", "Change in Price"),
    ("changeInQuantity", "Change in Quantity"),
    ("changeInUnrealized", "Change in Unrealized"),
    ("city", "City"),
    ("cityResidentialAddress", "Residential City"),
    ("clearingFirmID", "Clearing Firm ID"),
    ("clientFees", "Client Fees"),
    ("clientFeesCom", "Client Fees Com"),
    ("clientFeesMTD", "Client Fees MTD"),
    ("clientFeesSec", "Client Fees Sec"),
    ("clientFeesYTD", "Client Fees YTD"),
    ("clientReference", "Client Reference"),
    ("closePrice", "Close Price"),
    ("closeQuantity", "Close Quantity"),
    ("code", "Symbol"),
    ("collateralAmount", "Collateral Amount"),
    ("collateralPercentage", "Collateral %"),
    ("collateralPrice", "Collateral Price"),
    ("collateralRoundingRule", "Collateral Rounding Rule"),
    ("commisionsAndTax", "Fees and Taxes"),
    (
        "commissionCreditsRedemption",
        "Commission Credit Redemptions",
    ),
    (
        "commissionCreditsRedemptionCom",
        "Commission Credits Redemption Com",
    ),
    (
        "commissionCreditsRedemptionMTD",
        "Commission Credits Redemption MTD",
    ),
    (
        "commissionCreditsRedemptionSec",
        "Commission Credits Redemption Sec",
    ),
    (
        "commissionCreditsRedemptionYTD",
        "Commission Credits Redemption YTD",
    ),
    ("commissionReceivables", "Commission Receivables"),
    ("commissions", "Commissions"),
    ("commissionsAtPaxos", "Commissions at Paxos"),
    ("commissionsCom", "Commissions Com"),
    ("commissionsMTD", "Commissions MTD"),
    ("commissionsSec", "Commissions Sec"),
    ("commissionsYTD", "Commissions YTD"),
    ("commodities", "Commodities"),
    ("commoditiesInterest", "Commodities Interest"),
    ("commoditiesLong", "Commodities Long"),
    ("commoditiesPrincipal", "Commodities Principal"),
    ("commoditiesShort", "Commodities Short"),
    ("commodityType", "Product Type"),
    ("conid", "Instrument ID"),
    ("corporateActionProceeds", "Corporate Action Proceeds"),
    ("corporateActions", "Corporate Actions"),
    ("cost", "Basis Change"),
    ("costAdj", "Cost Adjustment"),
    ("costAdjustments", "Cost Adjustments"),
    ("costBasis", "Cost Basis"),
    ("costBasisMoney", "Cost Basis"),
    ("costBasisPrice", "Cost Price"),
    ("costPrice", "Cost Price"),
    ("count", "Count"),
    ("country", "Country"),
    ("countryResidentialAddress", "Residential Country"),
    ("credit", "Credit"),
    ("crypto", "Crypto"),
    ("cryptoLong", "Crypto Long"),
    ("cryptoShort", "Crypto Short"),
    ("currency", "Currency"),
    ("cusip", "CUSIP"),
    ("customerType", "Customer Type"),
    ("date", "Date"),
    ("dateClosed", "Account Closed"),
    ("dateFunded", "Account Funded"),
    ("dateOfBirth", "Date of Birth"),
    ("dateOpened", "Account Opened"),
    ("dateTime", "Date/Time"),
    ("debit", "Debit"),
    ("debitCardActivity", "Debit Card Activity"),
    ("debitCardActivityCom", "Debit Card Activity Com"),
    ("debitCardActivityMTD", "Debit Card Activity MTD"),
    ("debitCardActivitySec", "Debit Card Activity Sec"),
    ("debitCardActivityYTD", "Debit Card Activity YTD"),
    ("deliveryType", "Delivery Type"),
    ("depositWithdrawals", "Deposits/Withdrawals"),
    ("depositWithdrawalsCom", "Deposit Withdrawals Com"),
    ("depositWithdrawalsMTD", "Deposit Withdrawals MTD"),
    ("depositWithdrawalsSec", "Deposit Withdrawals Sec"),
    ("depositWithdrawalsYTD", "Deposit Withdrawals YTD"),
    ("deposits", "Deposits"),
    ("depositsCom", "Deposits Com"),
    ("depositsMTD", "Deposits MTD"),
    ("depositsSec", "Deposits Sec"),
    ("depositsWithdrawals", "Deposits/Withdrawals"),
    ("depositsYTD", "Deposits YTD"),
    ("description", "Description"),
    ("dividendAccruals", "Dividend Accruals"),
    ("dividendAccrualsLong", "Dividend Accruals Long"),
    ("dividendAccrualsShort", "Dividend Accruals Short"),
    ("dividendReinvestmentEnabled", "Dividend Reinvestment"),
    ("dividendType", "Dividend Type"),
    ("dividends", "Dividends"),
    ("dividendsCom", "Dividends Com"),
    ("dividendsMTD", "Dividends MTD"),
    ("dividendsSec", "Dividends Sec"),
    ("dividendsYTD", "Dividends YTD"),
    ("donations", "Donations"),
    ("donationsCom", "Donations Com"),
    ("donationsMTD", "Donations MTD"),
    ("donationsSec", "Donations Sec"),
    ("donationsYTD", "Donations YTD"),
    ("endOfPeriodValue", "End of Period Value"),
    ("endingAccrualBalance", "Ending Accrual Balance"),
    ("endingCash", "Ending Cash"),
    ("endingCashCom", "Ending Cash Com"),
    ("endingCashSec", "Ending Cash Sec"),
    ("endingSettledCash", "Ending Settled Cash"),
    ("endingSettledCashCom", "Ending Settled Cash Com"),
    ("endingSettledCashSec", "Ending Settled Cash Sec"),
    ("endingValue", "Ending Value"),
    (
        "eventContractInterestAccruals",
        "Event Contract Interest Accruals",
    ),
    (
        "eventContractInterestAccrualsLong",
        "Event Contract Interest Accruals Long",
    ),
    (
        "eventContractInterestAccrualsShort",
        "Event Contract Interest Accruals Short",
    ),
    ("exDate", "Ex Date"),
    ("excessFundSweep", "Excess Fund Sweep"),
    ("excessFundSweepCom", "Excess Fund Sweep Com"),
    ("excessFundSweepMTD", "Excess Fund Sweep MTD"),
    ("excessFundSweepSec", "Excess Fund Sweep Sec"),
    ("excessFundSweepYTD", "Excess Fund Sweep YTD"),
    ("excessQuantity", "Excess Quantity"),
    ("exchOrderId", "Exchange Order ID"),
    ("exchange", "Exchange"),
    ("expiry", "Expiry"),
    ("extExecID", "Secondary Execution ID"),
    (
        "fdicInsuredAccountInterestAccrualsComponent",
        "FDIC Insured Account Interest Accruals Component",
    ),
    (
        "fdicInsuredAccountInterestAccrualsComponentLong",
        "FDIC Insured Account Interest Accruals Component Long",
    ),
    (
        "fdicInsuredAccountInterestAccrualsComponentShort",
        "FDIC Insured Account Interest Accruals Component Short",
    ),
    (
        "fdicInsuredBankSweepAccountCashComponent",
        "FDIC Insured Bank Sweep Account Cash Component",
    ),
    (
        "fdicInsuredBankSweepAccountCashComponentLong",
        "FDIC Insured Bank Sweep Account Cash Component Long",
    ),
    (
        "fdicInsuredBankSweepAccountCashComponentShort",
        "FDIC Insured Bank Sweep Account Cash Component Short",
    ),
    ("fee", "Fee"),
    ("feeRate", "Fee Rate"),
    ("feesReceivables", "Fees Receivable"),
    ("feesReceivablesCom", "Fees Receivables Com"),
    ("feesReceivablesMTD", "Fees Receivables MTD"),
    ("feesReceivablesSec", "Fees Receivables Sec"),
    ("feesReceivablesYTD", "Fees Receivables YTD"),
    ("fifoPnlRealized", "Realized P/L"),
    ("fifoPnlUnrealized", "Unrealized P/L"),
    ("figi", "FIGI"),
    ("fineness", "Fineness"),
    ("forexCfdUnrealizedPl", "Forex CFD Unrealized P/L"),
    ("forexCfdUnrealizedPlLong", "Forex CFD Unrealized P/L Long"),
    (
        "forexCfdUnrealizedPlShort",
        "Forex CFD Unrealized P/L Short",
    ),
    ("forexCommissions", "Forex Commissions"),
    ("fromAcct", "From Account"),
    ("fromDate", "From Date"),
    ("functionalCurrency", "Functional Currency"),
    ("funds", "Funds"),
    ("fundsLong", "Funds Long"),
    ("fundsShort", "Funds Short"),
    ("futurePriceAdjustments", "Futures Price Adjustments"),
    ("fxCurrency", "Currency Pair"),
    ("fxPnl", "FX P/L"),
    ("fxRateToBase", "FX Rate"),
    ("fxTranslation", "FX Translation"),
    ("fxTranslationGainLoss", "FX Translation Gain/Loss"),
    ("fxTranslationGainLossCom", "FX Translation Gain Loss Com"),
    ("fxTranslationGainLossSec", "FX Translation Gain Loss Sec"),
    ("fxTranslationPnl", "FX Translation P/L"),
    ("grantActivity", "Grant Activity"),
    ("grossAmount", "Gross Amount"),
    ("grossLendFee", "Gross Lending Fee"),
    ("grossRate", "Gross Rate"),
    ("hasPendingTasks", "Pending Tasks"),
    ("holdingPeriodDateTime", "Holding Period Date/Time"),
    ("ibCommission", "Comm/Fee"),
    ("ibCommissionCurrency", "Commission Currency"),
    ("ibEntity", "Legal Entity"),
    ("ibExecID", "Execution ID"),
    ("ibOrderID", "Order ID"),
    ("ibuklInterest", "IB UKL Interest"),
    ("ibuklPrincipal", "IB UKL Principal"),
    ("incentiveCouponAccruals", "Incentive Coupon Accruals"),
    (
        "incentiveCouponAccrualsLong",
        "Incentive Coupon Accruals Long",
    ),
    (
        "incentiveCouponAccrualsShort",
        "Incentive Coupon Accruals Short",
    ),
    ("initialInvestment", "Initial Investment"),
    (
        "insuredBankDepositRedemptionCashComponent",
        "Insured Bank Deposit Redemption Cash Component",
    ),
    (
        "insuredBankDepositRedemptionCashComponentLong",
        "Insured Bank Deposit Redemption Cash Component Long",
    ),
    (
        "insuredBankDepositRedemptionCashComponentShort",
        "Insured Bank Deposit Redemption Cash Component Short",
    ),
    ("insuredDepositInterest", "Insured Deposit Interest"),
    ("insuredDepositInterestCom", "Insured Deposit Interest Com"),
    ("insuredDepositInterestMTD", "Insured Deposit Interest MTD"),
    ("insuredDepositInterestSec", "Insured Deposit Interest Sec"),
    ("insuredDepositInterestYTD", "Insured Deposit Interest YTD"),
    ("interest", "Interest"),
    ("interestAccrual", "Interest Accrual"),
    ("interestAccruals", "Interest Accruals"),
    ("interestAccrualsLong", "Interest Accruals Long"),
    ("interestAccrualsShort", "Interest Accruals Short"),
    ("interestAccrued", "Interest Accrued"),
    ("interestRate", "Interest Rate"),
    ("interestType", "Interest Type"),
    ("internalCashTransfers", "Internal Cash Transfers"),
    ("internalTransfers", "Internal Transfers"),
    ("internalTransfersCom", "Internal Transfers Com"),
    ("internalTransfersMTD", "Internal Transfers MTD"),
    ("internalTransfersSec", "Internal Transfers Sec"),
    ("internalTransfersYTD", "Internal Transfers YTD"),
    ("ipoSubscription", "IPO Subscription"),
    ("ipoSubscriptionCom", "IPO Subscription Com"),
    ("ipoSubscriptionLong", "IPO Subscription Long"),
    ("ipoSubscriptionMTD", "IPO Subscription MTD"),
    ("ipoSubscriptionSec", "IPO Subscription Sec"),
    ("ipoSubscriptionShort", "IPO Subscription Short"),
    ("ipoSubscriptionYTD", "IPO Subscription YTD"),
    ("isAPIOrder", "Electronic Order"),
    ("isin", "ISIN"),
    ("issueDate", "Issue Date"),
    ("issuer", "Issuer"),
    ("issuerCountryCode", "Issuer Country"),
    ("lastTradedDate", "Last Traded Date"),
    ("levelOfDetail", "Detail Level"),
    ("linkingAdjustments", "Linking Adjustments"),
    ("linkingAdjustmentsCom", "Linking Adjustments Com"),
    ("linkingAdjustmentsSec", "Linking Adjustments Sec"),
    ("listingExchange", "Listing Exch"),
    ("liteSurchargeAccruals", "Lite Surcharge Accruals"),
    ("liteSurchargeAccrualsLong", "Lite Surcharge Accruals Long"),
    (
        "liteSurchargeAccrualsShort",
        "Lite Surcharge Accruals Short",
    ),
    ("lotDescription", "Lot Description"),
    ("lotOpenDateTime", "Lot Open Date/Time"),
    ("marginBalance", "Margin Balance"),
    (
        "marginFinancingChargeAccruals",
        "Margin Financing Charge Accruals",
    ),
    (
        "marginFinancingChargeAccrualsLong",
        "Margin Financing Charge Accruals Long",
    ),
    (
        "marginFinancingChargeAccrualsShort",
        "Margin Financing Charge Accruals Short",
    ),
    ("markCurrentPrice", "Current Mark Price"),
    ("markPrice", "Close Price"),
    ("markPriorPrice", "Prior Mark Price"),
    ("markQuantity", "Mark Quantity"),
    ("marketFeeRate", "Market Fee Rate"),
    ("masterName", "Master Account Name"),
    ("maturity", "Maturity"),
    ("model", "Model"),
    ("mtm", "Mark-to-Market"),
    ("mtmAtPaxos", "MTM at Paxos"),
    ("mtmMTD", "Mark-to-Market MTD"),
    ("mtmPnl", "MTM P/L"),
    ("mtmPriorPeriodPositions", "MTM Prior Period Positions"),
    ("mtmTransactions", "MTM Transactions"),
    ("mtmYTD", "Mark-to-Market YTD"),
    ("multiplier", "Mult"),
    ("name", "Name"),
    ("netAmount", "Net Amount"),
    ("netCash", "Proceeds"),
    ("netFxTrading", "Net FX Trading"),
    ("netLendFee", "Net Lending Fee"),
    ("netLendFeeRate", "Net Lending Rate"),
    ("netShares", "Net Shares"),
    ("netTradesPurchases", "Net Trades Purchases"),
    ("netTradesPurchasesCom", "Net Trades Purchases Com"),
    ("netTradesPurchasesMTD", "Net Trades Purchases MTD"),
    ("netTradesPurchasesSec", "Net Trades Purchases Sec"),
    ("netTradesPurchasesYTD", "Net Trades Purchases YTD"),
    ("netTradesSales", "Net Trades Sales"),
    ("netTradesSalesCom", "Net Trades Sales Com"),
    ("netTradesSalesMTD", "Net Trades Sales MTD"),
    ("netTradesSalesSec", "Net Trades Sales Sec"),
    ("netTradesSalesYTD", "Net Trades Sales YTD"),
    ("notes", "Notes"),
    ("notesLong", "Notes Long"),
    ("notesShort", "Notes Short"),
    ("openCloseIndicator", "Open/Close Indicator"),
    ("openDateTime", "Open Date/Time"),
    ("openPrice", "Open Price"),
    ("options", "Options"),
    ("optionsLong", "Options Long"),
    ("optionsShort", "Options Short"),
    ("orderID", "Order ID"),
    ("orderReference", "Order Ref"),
    ("orderTime", "Order Time"),
    ("orderType", "Order Type"),
    ("origOrderID", "Original Order ID"),
    ("origTradeDate", "Original Trade Date"),
    ("origTradeID", "Original Trade ID"),
    ("origTradePrice", "Original Trade Price"),
    ("origTransactionID", "Original Transaction ID"),
    ("originatingOrderID", "Originating Order ID"),
    ("originatingTransactionID", "Originating Transaction ID"),
    ("other", "Other"),
    ("otherCom", "Other Com"),
    ("otherFees", "Other Fees"),
    ("otherFeesCom", "Other Fees Com"),
    ("otherFeesMTD", "Other Fees MTD"),
    ("otherFeesSec", "Other Fees Sec"),
    ("otherFeesYTD", "Other Fees YTD"),
    ("otherIncome", "Other Income"),
    ("otherIncomeCom", "Other Income Com"),
    ("otherIncomeMTD", "Other Income MTD"),
    ("otherIncomeSec", "Other Income Sec"),
    ("otherIncomeYTD", "Other Income YTD"),
    ("otherSec", "Other Sec"),
    ("otherWithAccruals", "Other with Accruals"),
    ("paxosTransfers", "Paxos Transfers"),
    ("paxosTransfersCom", "Paxos Transfers Com"),
    ("paxosTransfersMTD", "Paxos Transfers MTD"),
    ("paxosTransfersSec", "Paxos Transfers Sec"),
    ("paxosTransfersYTD", "Paxos Transfers YTD"),
    ("payDate", "Pay Date"),
    ("paymentInLieu", "Payment in Lieu"),
    ("paymentInLieuCom", "Payment in Lieu Com"),
    ("paymentInLieuMTD", "Payment in Lieu MTD"),
    ("paymentInLieuSec", "Payment in Lieu Sec"),
    ("paymentInLieuYTD", "Payment in Lieu YTD"),
    ("percentOfNAV", "Weight %"),
    ("period", "Period Kind"),
    ("physDel", "Physical Deliveries"),
    ("physDelLong", "Physical Deliveries Long"),
    ("physDelShort", "Physical Deliveries Short"),
    ("position", "Quantity"),
    ("positionActionID", "Position Action ID"),
    ("positionValue", "Value"),
    ("postalCode", "Postal Code"),
    ("postalCodeResidentialAddress", "Residential Postal Code"),
    ("prevClosePrice", "Previous Close Price"),
    ("prevCloseQuantity", "Previous Close Quantity"),
    ("price", "Price"),
    ("primaryEmail", "Email"),
    ("principalAdjustFactor", "Principal Adjust Factor"),
    ("priorMtmPnl", "Prior Period MTM P/L"),
    ("priorOpenMtm", "Prior Open MTM"),
    ("priorPeriodValue", "Prior Period Value"),
    ("proceeds", "Proceeds"),
    ("programBank", "Program Bank"),
    ("providerCryptoCash", "Provider Crypto Cash"),
    ("providerCryptoCashLong", "Provider Crypto Cash Long"),
    ("providerCryptoCashShort", "Provider Crypto Cash Short"),
    ("putCall", "Put/Call"),
    ("qty", "Quantity"),
    ("quantity", "Quantity"),
    ("queryName", "Query Name"),
    ("rate", "Rate"),
    ("realLTMTD", "Realized L/T MTD"),
    ("realLTYTD", "Realized L/T YTD"),
    ("realSTMTD", "Realized S/T MTD"),
    ("realSTYTD", "Realized S/T YTD"),
    ("realized", "Realized P/L"),
    ("realizedForexVm", "Realized Forex Variation Margin"),
    ("realizedForexVmCom", "Realized Forex Variation Margin Com"),
    ("realizedForexVmMTD", "Realized Forex Variation Margin MTD"),
    ("realizedForexVmSec", "Realized Forex Variation Margin Sec"),
    ("realizedForexVmYTD", "Realized Forex Variation Margin YTD"),
    ("realizedLTLoss", "Realized L/T Loss"),
    ("realizedLTProfit", "Realized L/T Profit"),
    ("realizedPL", "Realized P/L"),
    ("realizedPnl", "Realized P/L"),
    ("realizedPnlMTD", "Realized P/L MTD"),
    ("realizedPnlYTD", "Realized P/L YTD"),
    ("realizedSTLoss", "Realized S/T Loss"),
    ("realizedSTProfit", "Realized S/T Profit"),
    ("realizedVm", "Realized Variation Margin"),
    ("realizedVmCom", "Realized Variation Margin Com"),
    ("realizedVmMTD", "Realized Variation Margin MTD"),
    ("realizedVmSec", "Realized Variation Margin Sec"),
    ("realizedVmYTD", "Realized Variation Margin YTD"),
    ("recurringTransactions", "Recurring Transactions"),
    ("referralFee", "Referral Fee"),
    ("referralFeeCom", "Referral Fee Com"),
    ("referralFeeMTD", "Referral Fee MTD"),
    ("referralFeeSec", "Referral Fee Sec"),
    ("referralFeeYTD", "Referral Fee YTD"),
    ("regFINRATradingActivityFee", "Trading Activity Fee"),
    ("regOther", "Other Regulatory Fees"),
    ("regSection31TransactionFee", "Regulatory Transaction Fee"),
    ("relatedTradeID", "Related Trade ID"),
    ("relatedTransactionID", "Related Transaction ID"),
    ("reportDate", "Report Date"),
    ("requestID", "Request ID"),
    ("rtn", "Reported Trade Number"),
    ("salesTax", "Sales Tax"),
    ("salesTaxCom", "Sales Tax Com"),
    ("salesTaxMTD", "Sales Tax MTD"),
    ("salesTaxSec", "Sales Tax Sec"),
    ("salesTaxYTD", "Sales Tax YTD"),
    ("securitiesInterest", "Securities Interest"),
    ("securitiesPrincipal", "Securities Principal"),
    ("securityID", "Security ID"),
    ("securityIDType", "Security ID Type"),
    ("serialNumber", "Serial Number"),
    ("settleDate", "Settle Date"),
    ("settleDateTarget", "Target Settlement Date"),
    ("settledCash", "Settled Cash"),
    ("settlementPolicyMethod", "Settlement Policy"),
    ("sharesAtIb", "Shares at Firm"),
    ("sharesBorrowed", "Shares Borrowed"),
    ("sharesLent", "Shares Lent"),
    ("side", "Side"),
    ("slbCashCollateral", "Securities Lending Cash Collateral"),
    (
        "slbCashCollateralLong",
        "Securities Lending Cash Collateral Long",
    ),
    (
        "slbCashCollateralShort",
        "Securities Lending Cash Collateral Short",
    ),
    (
        "slbDirectSecuritiesBorrowed",
        "Securities Lending Direct Securities Borrowed",
    ),
    (
        "slbDirectSecuritiesBorrowedLong",
        "Securities Lending Direct Securities Borrowed Long",
    ),
    (
        "slbDirectSecuritiesBorrowedShort",
        "Securities Lending Direct Securities Borrowed Short",
    ),
    (
        "slbDirectSecuritiesLent",
        "Securities Lending Direct Securities Lent",
    ),
    (
        "slbDirectSecuritiesLentLong",
        "Securities Lending Direct Securities Lent Long",
    ),
    (
        "slbDirectSecuritiesLentShort",
        "Securities Lending Direct Securities Lent Short",
    ),
    ("slbEndingCashCollateral", "Lending Ending Cash Collateral"),
    (
        "slbEndingCashCollateralCom",
        "Securities Lending Ending Cash Collateral Com",
    ),
    (
        "slbEndingCashCollateralSec",
        "Securities Lending Ending Cash Collateral Sec",
    ),
    ("slbNetCash", "Lending Net Cash"),
    ("slbNetCashCom", "Securities Lending Net Cash Com"),
    ("slbNetCashSec", "Securities Lending Net Cash Sec"),
    (
        "slbNetSecuritiesLentActivity",
        "Lending Net Securities Lent Activity",
    ),
    (
        "slbNetSecuritiesLentActivityCom",
        "Securities Lending Net Securities Lent Activity Com",
    ),
    (
        "slbNetSecuritiesLentActivitySec",
        "Securities Lending Net Securities Lent Activity Sec",
    ),
    ("slbNetSettledCash", "Lending Net Settled Cash"),
    (
        "slbNetSettledCashCom",
        "Securities Lending Net Settled Cash Com",
    ),
    (
        "slbNetSettledCashSec",
        "Securities Lending Net Settled Cash Sec",
    ),
    (
        "slbStartingCashCollateral",
        "Lending Starting Cash Collateral",
    ),
    (
        "slbStartingCashCollateralCom",
        "Securities Lending Starting Cash Collateral Com",
    ),
    (
        "slbStartingCashCollateralSec",
        "Securities Lending Starting Cash Collateral Sec",
    ),
    ("slbTransactionId", "Lending Transaction ID"),
    ("softDollars", "Soft Dollars"),
    ("softDollarsLong", "Soft Dollars Long"),
    ("softDollarsShort", "Soft Dollars Short"),
    ("startDate", "Start Date"),
    ("startingAccrualBalance", "Starting Accrual Balance"),
    ("startingCash", "Starting Cash"),
    ("startingCashCom", "Starting Cash Com"),
    ("startingCashSec", "Starting Cash Sec"),
    ("startingValue", "Starting Value"),
    ("state", "State"),
    ("stateResidentialAddress", "Residential State"),
    ("stock", "Stock"),
    ("stockLong", "Stock Long"),
    ("stockShort", "Stock Short"),
    ("street", "Street"),
    ("street2", "Street 2"),
    ("street2ResidentialAddress", "Residential Street 2"),
    ("streetResidentialAddress", "Residential Street"),
    ("strike", "Strike"),
    ("subCategory", "Asset Sub-Category"),
    ("syepEnrollmentStatus", "SYEP Enrollment"),
    ("symbol", "Symbol"),
    ("tax", "Tax"),
    ("taxLotMatchingMethod", "Tax Lot Method"),
    ("taxReceivables", "Tax Receivables"),
    ("taxReceivablesCom", "Tax Receivables Com"),
    ("taxReceivablesMTD", "Tax Receivables MTD"),
    ("taxReceivablesSec", "Tax Receivables Sec"),
    ("taxReceivablesYTD", "Tax Receivables YTD"),
    ("taxes", "Taxes"),
    (
        "thirdPartyClearingCharge",
        "Third-Party Clearing Commission",
    ),
    (
        "thirdPartyExecutionCharge",
        "Third-Party Execution Commission",
    ),
    (
        "thirdPartyRegulatoryCharge",
        "Third-Party Regulatory Charge",
    ),
    ("ticketCharge", "Ticket Charge"),
    ("tierBreak", "Tier Reached"),
    ("time", "Time"),
    ("toAcct", "To Account"),
    ("toDate", "To Date"),
    ("total", "Total"),
    ("totalCharges", "Total Charges"),
    ("totalCommission", "Total Commission"),
    ("totalFifoPnl", "Total FIFO P/L"),
    ("totalInterest", "Total Interest"),
    ("totalLong", "Total Long"),
    ("totalPrincipal", "Total Principal"),
    ("totalRealizedPnl", "Realized Total"),
    ("totalShort", "Total Short"),
    ("totalUnrealizedPnl", "Unrealized Total"),
    ("totalWithAccruals", "Total with Accruals"),
    ("tradeCode", "Trade Code"),
    ("tradeCommission", "Commission"),
    ("tradeDate", "Date/Time"),
    ("tradeGross", "Gross Amount"),
    ("tradeID", "Trade ID"),
    ("tradeMoney", "Notional Value"),
    ("tradePrice", "Trade Price"),
    ("tradeQuantity", "Quantity"),
    ("tradeTax", "Tax"),
    ("traderID", "Trader ID"),
    ("tradingPermissions", "Trading Permissions"),
    ("transactionID", "Transaction ID"),
    ("transactionMtm", "Transaction MTM"),
    ("transactionTax", "Transaction Tax"),
    ("transactionTaxCom", "Transaction Tax Com"),
    ("transactionTaxMTD", "Transaction Tax MTD"),
    ("transactionTaxSec", "Transaction Tax Sec"),
    ("transactionTaxYTD", "Transaction Tax YTD"),
    ("transactionType", "Transaction Type"),
    ("transactions", "Transactions"),
    ("transferredPnl", "Transferred P/L"),
    ("transferredPnlAdjustments", "Transferred P/L Adjustments"),
    ("transfers", "Transfers"),
    ("twr", "Time Weighted Rate of Return"),
    ("type", "Type"),
    ("underlyingCategory", "Underlying Category"),
    ("underlyingConid", "Underlying Instrument ID"),
    ("underlyingListingExchange", "Underlying Listing Exch"),
    ("underlyingSecurityID", "Underlying Security ID"),
    ("underlyingSymbol", "Underlying Symbol"),
    ("uniqueID", "Unique ID"),
    ("unrealizedLTLoss", "Unrealized L/T Loss"),
    ("unrealizedLTProfit", "Unrealized L/T Profit"),
    ("unrealizedLoss", "Unrealized Loss"),
    ("unrealizedPL", "Unrealized P/L"),
    ("unrealizedProfit", "Unrealized Profit"),
    ("unrealizedSTLoss", "Unrealized S/T Loss"),
    ("unrealizedSTProfit", "Unrealized S/T Profit"),
    ("value", "Value"),
    ("valueDate", "Value Date"),
    ("vestingDate", "Vesting Date"),
    ("volatilityOrderLink", "Volatility Order Link"),
    ("weight", "Weight"),
    ("whenGenerated", "When Generated"),
    ("whenRealized", "Realization Basis"),
    ("whenReopened", "Reopen Basis"),
    ("withdrawals", "Withdrawals"),
    ("withdrawalsCom", "Withdrawals Com"),
    ("withdrawalsMTD", "Withdrawals MTD"),
    ("withdrawalsSec", "Withdrawals Sec"),
    ("withdrawalsYTD", "Withdrawals YTD"),
    ("withholding871m", "Withholding 871-M"),
    ("withholding871mCom", "Withholding 871 M Com"),
    ("withholding871mMTD", "Withholding 871 M MTD"),
    ("withholding871mSec", "Withholding 871 M Sec"),
    ("withholding871mYTD", "Withholding 871 M YTD"),
    ("withholdingCollectedTax", "Collected Withholding Tax"),
    (
        "withholdingCollectedTaxCom",
        "Withholding Collected Tax Com",
    ),
    (
        "withholdingCollectedTaxMTD",
        "Withholding Collected Tax MTD",
    ),
    (
        "withholdingCollectedTaxSec",
        "Withholding Collected Tax Sec",
    ),
    (
        "withholdingCollectedTaxYTD",
        "Withholding Collected Tax YTD",
    ),
    ("withholdingTax", "Withholding Tax"),
    ("withholdingTaxCollected", "Withholding Tax Collected"),
    ("withholdingTaxCom", "Withholding Tax Com"),
    ("withholdingTaxMTD", "Withholding Tax MTD"),
    ("withholdingTaxSec", "Withholding Tax Sec"),
    ("withholdingTaxYTD", "Withholding Tax YTD"),
];

/// Attribute names whose value is a compact date (`YYYYMMDD`).
const DATE_ATTRS: [&str; 22] = [
    "availableForTradingDate",
    "dateClosed",
    "dateFunded",
    "dateOfBirth",
    "dateOpened",
    "exDate",
    "expiry",
    "fromDate",
    "issueDate",
    "lastTradedDate",
    "maturity",
    "origTradeDate",
    "payDate",
    "reportDate",
    "settleDate",
    "settleDateTarget",
    "startDate",
    "tradeDate",
    "toDate",
    "valueDate",
    "vestingDate",
    "date",
];

/// Attribute names whose value is `YYYYMMDD;HH,MM,SS`.
const DATETIME_ATTRS: [&str; 5] = [
    "dateTime",
    "holdingPeriodDateTime",
    "lotOpenDateTime",
    "openDateTime",
    "whenGenerated",
];

/// `YYYYMMDD` to `YYYY-MM-DD`; anything else passes through.
pub fn iso_date(v: &str) -> String {
    let b = v.as_bytes();
    if b.len() == 8 && b.iter().all(|c| c.is_ascii_digit()) {
        let s = v.as_bytes();
        return format!(
            "{}-{}-{}",
            std::str::from_utf8(&s[..4]).unwrap_or(v),
            std::str::from_utf8(&s[4..6]).unwrap_or(v),
            std::str::from_utf8(&s[6..8]).unwrap_or(v)
        );
    }
    v.to_string()
}

/// `YYYYMMDD;HH,MM,SS` or `YYYYMMDD;HHMMSS` (the WebService form) to
/// `YYYY-MM-DD, HH:MM:SS`; a bare compact date to its ISO form;
/// anything else passes through.
fn iso_datetime(v: &str) -> String {
    match v.split_once(';') {
        Some((d, t)) if d.len() == 8 && d.bytes().all(|c| c.is_ascii_digit()) && is_time(t) => {
            format!("{}, {}", iso_date(d), hhmmss(t))
        }
        _ => iso_date(v),
    }
}

/// `HH,MM,SS` or `HHMMSS`.
fn is_time(v: &str) -> bool {
    let parts: Vec<&str> = v.split(',').collect();
    if parts.len() == 3 {
        return parts
            .iter()
            .all(|p| p.len() == 2 && p.bytes().all(|c| c.is_ascii_digit()));
    }
    v.len() == 6 && v.bytes().all(|c| c.is_ascii_digit())
}

fn hhmmss(v: &str) -> String {
    let parts: Vec<&str> = v.split(',').collect();
    if parts.len() == 3 {
        return format!("{}:{}:{}", parts[0], parts[1], parts[2]);
    }
    format!("{}:{}:{}", &v[..2], &v[2..4], &v[4..6])
}

pub fn known_section(el: &str) -> bool {
    SECTIONS.iter().any(|(e, _)| *e == el)
}

pub fn known_field(attr: &str) -> bool {
    FIELDS.iter().any(|(a, _)| *a == attr)
}

/// Frozen element→title pairs; coverage tests iterate these.
pub fn section_entries() -> &'static [(&'static str, &'static str)] {
    &SECTIONS
}

/// Frozen attribute→name pairs; coverage tests iterate these.
pub fn field_entries() -> &'static [(&'static str, &'static str)] {
    &FIELDS
}

pub fn section_title(el: &str) -> String {
    SECTIONS
        .iter()
        .find(|(e, _)| *e == el)
        .map(|(_, t)| (*t).to_string())
        .unwrap_or_else(|| title_words(el))
}

pub fn field_name(attr: &str) -> String {
    FIELDS
        .iter()
        .find(|(a, _)| *a == attr)
        .map(|(_, n)| (*n).to_string())
        .unwrap_or_else(|| title_words(attr))
}

/// Value adaptation by attribute (plan D6b): compact dates to ISO,
/// compact datetimes to the fixture's joined form. Money and
/// percentages pass through for `dec`.
pub fn value_form(attr: &str, value: &str) -> String {
    if DATETIME_ATTRS.contains(&attr) {
        iso_datetime(value)
    } else if DATE_ATTRS.contains(&attr) {
        iso_date(value)
    } else {
        value.to_string()
    }
}

/// Canonical column order for sections whose CSV twin defines it.
pub fn prefix(section: &str) -> &'static [&'static str] {
    match section {
        "Trades" => &[
            "Date/Time",
            "Currency",
            "Symbol",
            "Buy/Sell",
            "Quantity",
            "Trade Price",
            "Proceeds",
            "Comm/Fee",
            "Realized P/L",
        ],
        "Open Positions" => &[
            "Symbol",
            "Quantity",
            "Close Price",
            "Value",
            "Cost Basis",
            "Currency",
        ],
        "Change in NAV" => &["Field", "Value"],
        "Net Asset Value" => &["Asset Class", "Current Total", "Report Date"],
        "Interest Accruals" => &["Currency", "Field", "Value"],
        "Cash Report" => &[
            "Currency",
            "Currency Summary",
            "Total",
            "Month to Date",
            "Year to Date",
            "Securities",
            "Commodities",
        ],
        "Financial Instrument Information" => &["Symbol", "Description", "Asset Category"],
        _ => &[],
    }
}

/// Item attributes of the wide→long Interest Accruals row (plan D6a).
const IA_ITEMS: [&str; 5] = [
    "startingAccrualBalance",
    "endingAccrualBalance",
    "interestAccrued",
    "fxTranslation",
    "accrualReversal",
];

/// Statement meta attributes carried on every XML row, not items.
const META_ATTRS: [&str; 9] = [
    "accountId",
    "acctAlias",
    "model",
    "levelOfDetail",
    "currency",
    "fromDate",
    "toDate",
    "serialNumber",
    "conid",
];

/// Turn one element into output rows of `(canonical field, adapted
/// value)` pairs. Wide→long sections unfold to one row per item; all
/// other elements produce one row. `tradeDate` (+`time`) and
/// `dateTime` collapse into the single `Date/Time` field.
pub fn reshape(section: &str, attrs: &[(String, String)]) -> Vec<Vec<(String, String)>> {
    match section {
        "Interest Accruals" => unfold_eav(attrs, "Currency", &IA_ITEMS),
        "Change in NAV" => unfold_nav(attrs),
        "Cash Report" => unfold_cash(attrs),
        "Net Asset Value" => unfold_nav_classes(attrs),
        _ => {
            let mut row = row_pairs(attrs);
            for (sec, from, to) in SECTION_ALIASES {
                if section == sec {
                    if let Some(p) = row.iter_mut().find(|(n, _)| n == from) {
                        p.0 = to.to_string();
                    }
                }
            }
            vec![row]
        }
    }
}

/// CSV-twin column names a section prints that the global attr table
/// cannot express without breaking other sections' readers. `value`
/// renders "Value" everywhere else; only the FX-position twin is the
/// CSV "Value in USD" column. `fxCurrency` stays "Currency Pair" — a
/// pair string is not a currency code.
const SECTION_ALIASES: [(&str, &str, &str); 2] = [
    ("Forex Balances", "Value", "Value in USD"),
    ("Forex Balances", "Cost Basis", "Cost Basis in USD"),
];

/// What one `StatementOfFundsLine` becomes (parity plan S6).
pub enum FundsRow {
    /// Project into a CSV section shape under the given title.
    Project(&'static str, Vec<(String, String)>),
    /// Deliberately not ingested (duplicate or twin-less content).
    Drop,
    /// Unknown code: keep today's wide passthrough under the
    /// container title, visible rather than silently dropped.
    Pass,
}

/// Ingested activity codes and their CSV section twins. The table is
/// pinned by the corpus code census: BUY/SELL duplicate the Trades
/// section (Trade MTM), ADJ is position MTM / FX translation / option
/// settlement cash, OFEE is market-data subscriptions, PIL is taxed
/// as interest, not as dividends — none has an activity-CSV twin to
/// project into, so all are Drop, counted in docs not silently.
pub fn funds_row(attrs: &[(String, String)]) -> FundsRow {
    let get = |k: &str| {
        attrs
            .iter()
            .find(|(a, _)| a == k)
            .map(|(_, v)| v.trim().to_string())
    };
    let Some(code) = get("activityCode") else {
        return FundsRow::Pass;
    };
    let amount = get("amount").unwrap_or_default();
    let currency = get("currency").unwrap_or_default();
    let date = get("date").map(|d| iso_date(&d)).unwrap_or_default();
    let desc = get("activityDescription").unwrap_or_default();
    match code.as_str() {
        "DIV" => FundsRow::Project(
            "Dividends",
            vec![
                ("Currency".to_string(), currency),
                ("Date".to_string(), date),
                ("Symbol".to_string(), get("symbol").unwrap_or_default()),
                ("Description".to_string(), desc),
                ("Amount".to_string(), amount),
            ],
        ),
        "DINT" | "CINT" => FundsRow::Project(
            "Interest",
            vec![
                ("Currency".to_string(), currency),
                ("Date".to_string(), date),
                ("Description".to_string(), desc),
                ("Amount".to_string(), amount),
            ],
        ),
        "DEP" | "WITH" => FundsRow::Project(
            "Deposits & Withdrawals",
            vec![
                ("Currency".to_string(), currency),
                ("Date".to_string(), date),
                (
                    "Type".to_string(),
                    if code == "DEP" {
                        "Deposit".to_string()
                    } else {
                        "Withdrawal".to_string()
                    },
                ),
                ("Description".to_string(), desc),
                ("Amount".to_string(), amount),
            ],
        ),
        "BUY" | "SELL" | "ADJ" | "OFEE" | "PIL" => FundsRow::Drop,
        _ => FundsRow::Pass,
    }
}

/// Asset-class columns of `EquitySummaryByReportDateInBase` projected
/// to the CSV NAV table 1 labels (parity plan S3). Long/Short splits
/// and accrual components stay internal: the weights closure check
/// counts their gap against Total, they are never silent.
const NAV_CLASSES: [(&str, &str); 9] = [
    ("stock", "Stock"),
    ("funds", "Fund"),
    ("bonds", "Bond"),
    ("notes", "Note"),
    ("options", "Option"),
    ("commodities", "Commodity"),
    ("crypto", "Crypto"),
    ("cash", "Cash"),
    ("total", "Total"),
];

/// One wide NAV row to one long row per printed asset-class column.
fn unfold_nav_classes(attrs: &[(String, String)]) -> Vec<Vec<(String, String)>> {
    let date = attrs
        .iter()
        .find(|(k, _)| k == "reportDate")
        .map(|(_, v)| iso_date(v));
    let mut rows = Vec::new();
    for (attr, label) in NAV_CLASSES {
        if let Some((_, v)) = attrs.iter().find(|(k, _)| k == attr) {
            let mut row = vec![
                ("Asset Class".to_string(), label.to_string()),
                ("Current Total".to_string(), v.clone()),
            ];
            if let Some(d) = &date {
                row.push(("Report Date".to_string(), d.clone()));
            }
            rows.push(row);
        }
    }
    rows
}

fn row_pairs(attrs: &[(String, String)]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::with_capacity(attrs.len());
    let mut dt: Option<String> = None;
    let trade_date = attrs
        .iter()
        .find(|(k, _)| k == "tradeDate")
        .map(|(_, v)| iso_date(v));
    let time = attrs
        .iter()
        .find(|(k, _)| k == "time")
        .map(|(_, v)| v.clone())
        .filter(|t| is_time(t));
    if let Some(d) = &trade_date {
        dt = Some(match &time {
            Some(t) => format!("{d}, {}", hhmmss(t)),
            None => d.clone(),
        });
    }
    for (k, v) in attrs {
        if k == "tradeDate" || (k == "time" && trade_date.is_some()) {
            continue;
        }
        if k == "dateTime" {
            dt = Some(iso_datetime(v));
            continue;
        }
        out.push((field_name(k), value_form(k, v)));
    }
    if let Some(d) = dt {
        out.insert(0, ("Date/Time".to_string(), d));
    }
    out
}

fn unfold_eav(
    attrs: &[(String, String)],
    ccy_field: &str,
    items: &[&str],
) -> Vec<Vec<(String, String)>> {
    let ccy = attrs
        .iter()
        .find(|(k, _)| k == "currency")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    let mut rows = Vec::new();
    for item in items {
        if let Some((_, v)) = attrs.iter().find(|(k, _)| k == item) {
            rows.push(vec![
                (ccy_field.to_string(), ccy.clone()),
                ("Field".to_string(), field_name(item)),
                ("Value".to_string(), value_form(item, v)),
            ]);
        }
    }
    rows
}

fn unfold_nav(attrs: &[(String, String)]) -> Vec<Vec<(String, String)>> {
    attrs
        .iter()
        .filter(|(k, _)| !META_ATTRS.contains(&k.as_str()) && k != "currency")
        .map(|(k, v)| {
            vec![
                ("Field".to_string(), field_name(k)),
                ("Value".to_string(), value_form(k, v)),
            ]
        })
        .collect()
}

const CASH_BUCKETS: [(&str, &str); 4] = [
    ("MTD", "Month to Date"),
    ("YTD", "Year to Date"),
    ("Sec", "Securities"),
    ("Com", "Commodities"),
];

fn unfold_cash(attrs: &[(String, String)]) -> Vec<Vec<(String, String)>> {
    let ccy = attrs
        .iter()
        .find(|(k, _)| k == "currency")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    let mut order: Vec<String> = Vec::new();
    let row_of = |name: &str, order: &mut Vec<String>| -> usize {
        if let Some(i) = order.iter().position(|b| b == name) {
            return i;
        }
        order.push(name.to_string());
        order.len() - 1
    };
    let mut rows: Vec<Vec<(String, String)>> = Vec::new();
    for (k, v) in attrs {
        if META_ATTRS.contains(&k.as_str()) || k == "currency" {
            continue;
        }
        let (base, bucket) = match CASH_BUCKETS.iter().find(|(s, _)| {
            k.len() > s.len() + 1
                && k.ends_with(s)
                && k.as_bytes()[k.len() - s.len()].is_ascii_uppercase()
        }) {
            Some((s, col)) => (&k[..k.len() - s.len()], Some(*col)),
            None => (k.as_str(), Some("Total")),
        };
        if base.is_empty() {
            continue;
        }
        let i = row_of(base, &mut order);
        while rows.len() <= i {
            rows.push(Vec::new());
        }
        let label = field_name(base);
        if rows[i].is_empty() {
            rows[i].push(("Currency".to_string(), ccy.clone()));
            // The owner ruling (2026-12-10): "Currency Summary" is the
            // per-currency row-label column of the CSV cash twin.
            rows[i].push(("Currency Summary".to_string(), label));
        }
        let col = bucket.unwrap_or("Total");
        rows[i].push((col.to_string(), value_form(base, v)));
    }
    rows
}

/// camelCase / PascalCase to Title Case words, keeping acronyms.
fn title_words(name: &str) -> String {
    let b = name.as_bytes();
    let mut ws: Vec<String> = Vec::new();
    let mut start = 0;
    for i in 1..b.len() {
        let p = b[i - 1];
        let c = b[i];
        let next = b.get(i + 1).copied();
        let cut = ((p.is_ascii_lowercase() || p.is_ascii_digit()) && c.is_ascii_uppercase())
            || (p.is_ascii_uppercase()
                && c.is_ascii_uppercase()
                && next.is_some_and(|n| n.is_ascii_lowercase()))
            || (p.is_ascii_alphabetic() != c.is_ascii_alphabetic()
                && (p.is_ascii_digit() || c.is_ascii_digit()));
        if cut {
            ws.push(String::from_utf8_lossy(&b[start..i]).into_owned());
            start = i;
        }
    }
    if start < b.len() {
        ws.push(String::from_utf8_lossy(&b[start..]).into_owned());
    }
    for w in ws.iter_mut() {
        let acronym = w.len() > 1
            && w.bytes()
                .all(|c| !c.is_ascii_lowercase() && c.is_ascii_alphabetic());
        if acronym {
            continue;
        }
        let mut first = true;
        *w = w
            .chars()
            .map(|c| {
                if first {
                    first = false;
                    c.to_ascii_uppercase()
                } else {
                    c
                }
            })
            .collect();
    }
    ws.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_sections_and_fields() {
        assert_eq!(section_title("OpenPositions"), "Open Positions");
        assert_eq!(
            section_title("OptionEAE"),
            "Option Exercises Assignments and Expirations"
        );
        assert_eq!(section_title("WhateverNewThing"), "Whatever New Thing");
        assert_eq!(field_name("accountId"), "Account");
        assert_eq!(field_name("markPrice"), "Close Price");
        assert_eq!(field_name("someBrandNewAttr"), "Some Brand New Attr");
    }

    #[test]
    fn adapts_dates() {
        assert_eq!(iso_date("20240103"), "2024-01-03");
        assert_eq!(iso_date("2024-01-03"), "2024-01-03");
        assert_eq!(iso_datetime("20240103;09,30,00"), "2024-01-03, 09:30:00");
        assert_eq!(iso_datetime("20240103;093000"), "2024-01-03, 09:30:00");
        assert_eq!(iso_datetime("20240103"), "2024-01-03");
        assert_eq!(
            value_form("dateTime", "20240103;093000"),
            "2024-01-03, 09:30:00"
        );
        assert_eq!(value_form("tradePrice", "(1,000.00)"), "(1,000.00)");
    }

    #[test]
    fn joins_trade_date_and_time() {
        let attrs = vec![
            ("symbol".to_string(), "AAA".to_string()),
            ("tradeDate".to_string(), "20240103".to_string()),
            ("time".to_string(), "09,30,00".to_string()),
        ];
        let rows = reshape("Trades", &attrs);
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0][0],
            ("Date/Time".to_string(), "2024-01-03, 09:30:00".to_string())
        );
    }

    #[test]
    fn funds_row_projects_ingested_and_drops_the_rest() {
        let div = vec![
            ("activityCode".to_string(), "DIV".to_string()),
            ("currency".to_string(), "USD".to_string()),
            ("date".to_string(), "20240215".to_string()),
            ("symbol".to_string(), "ZZZ".to_string()),
            ("amount".to_string(), "40.00".to_string()),
        ];
        match funds_row(&div) {
            FundsRow::Project(title, cells) => {
                assert_eq!(title, "Dividends");
                assert_eq!(cells[1], ("Date".to_string(), "2024-02-15".to_string()));
                assert!(cells.contains(&("Amount".to_string(), "40.00".to_string())));
            }
            _ => panic!("DIV must project"),
        }
        let cint = vec![
            ("activityCode".to_string(), "CINT".to_string()),
            ("amount".to_string(), "8.00".to_string()),
        ];
        match funds_row(&cint) {
            FundsRow::Project("Interest", cells) => {
                assert!(cells.contains(&("Amount".to_string(), "8.00".to_string())));
            }
            _ => panic!("CINT must project to Interest"),
        }
        let dep = vec![("activityCode".to_string(), "DEP".to_string())];
        match funds_row(&dep) {
            FundsRow::Project("Deposits & Withdrawals", cells) => {
                assert!(cells.contains(&("Type".to_string(), "Deposit".to_string())));
            }
            _ => panic!("DEP must project"),
        }
        for code in ["BUY", "SELL", "ADJ", "OFEE", "PIL"] {
            let attrs = vec![("activityCode".to_string(), code.to_string())];
            assert!(matches!(funds_row(&attrs), FundsRow::Drop), "{code}");
        }
        let unknown = vec![("activityCode".to_string(), "ZZZ".to_string())];
        assert!(matches!(funds_row(&unknown), FundsRow::Pass));
    }

    #[test]
    fn nav_class_unfold_projects_csv_table() {
        let attrs = vec![
            ("accountId".to_string(), "U1".to_string()),
            ("reportDate".to_string(), "20240103".to_string()),
            ("stock".to_string(), "10".to_string()),
            ("cash".to_string(), "2.5".to_string()),
            ("stockLong".to_string(), "10".to_string()),
            ("total".to_string(), "12.5".to_string()),
        ];
        let rows = reshape("Net Asset Value", &attrs);
        assert_eq!(rows.len(), 3, "stock+cash+total, Long split internal");
        assert_eq!(
            rows[0],
            vec![
                ("Asset Class".to_string(), "Stock".to_string()),
                ("Current Total".to_string(), "10".to_string()),
                ("Report Date".to_string(), "2024-01-03".to_string()),
            ]
        );
        assert_eq!(rows[2][0].1, "Total");
    }

    #[test]
    fn cash_unfold_groups_item_by_bucket() {
        let attrs = vec![
            ("currency".to_string(), "USD".to_string()),
            ("commissions".to_string(), "1".to_string()),
            ("commissionsMTD".to_string(), "2".to_string()),
            ("commissionsSec".to_string(), "3".to_string()),
            ("commissionsCom".to_string(), "4".to_string()),
            ("commissionsYTD".to_string(), "5".to_string()),
        ];
        let rows = reshape("Cash Report", &attrs);
        assert_eq!(rows.len(), 1);
        let want: Vec<(String, String)> = vec![
            ("Currency".into(), "USD".into()),
            ("Currency Summary".into(), "Commissions".into()),
            ("Total".into(), "1".into()),
            ("Month to Date".into(), "2".into()),
            ("Securities".into(), "3".into()),
            ("Commodities".into(), "4".into()),
            ("Year to Date".into(), "5".into()),
        ];
        assert_eq!(rows[0], want);
    }

    #[test]
    fn nav_unfold_skips_meta() {
        let attrs = vec![
            ("accountId".to_string(), "U1".to_string()),
            ("interest".to_string(), "-12.34".to_string()),
            ("mtm".to_string(), "1234.56".to_string()),
        ];
        let rows = reshape("Change in NAV", &attrs);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0][0].1, "Interest");
        assert_eq!(rows[1][0].1, "Mark-to-Market");
    }
}
